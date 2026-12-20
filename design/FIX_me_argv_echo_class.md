# FIX: me never prints the text of an argument it did not use (argv echo class, MBG-W7..W9)

- Source that binds: coordinator `agent-reports/architect-me-clap-echo-1208.md` Q1-Q3 (persisted at coordinator
  `38ccac71d`). The ruling is the fix: its texts, exit codes, RED rows, tests that change, lockstep and patch. Its
  wording row is `/scratch/cache/arch-me-clapecho/logs/wording-row.md` (§4.1, verbatim, plus the STOP-5 addition).
- Rows closed by this PR (coordinator `status/secret-criticals.md`):
  - `me-argv-guard-phrase-residue-2` (I, secret; `:685`): the forms the four residue patches still leave to clap
    (two or more words off the list, words cut below four letters, glued words) are no longer echoed at rc 64.
  - `me-error-path-echo` (M, secret; `:688`): the `--in` / `sysw show` read, `--out` / `--manifest` write,
    manifest-is-a-plate and `--preview` errors no longer print the path typed.
  - `tk-bare-positional-clap-echo` (M, secret; `:81`), **the engrave half only**: `me` no longer echoes a bare
    positional or a bad value. The toolkit half stays open.
- Not closed here (same class, filed by the architect, routed to architect-tools-clap-echo-1208):
  `ms-clap-error-argv-echo-class`, `mk-clap-error-argv-echo-class`, `md-clap-error-argv-echo-class` (I each).
- Stacking: this is the NEXT me PR, stacked on the residue PR (branch `fix/me-argv-residue-1208`, doc
  `design/FIX_me_argv_guard_residue.md`, head `b3111330` when this was written). That doc is still being folded and
  a separate architect (architect-me-residue-w3w4-1208) may change the guard. This document cites the residue texts
  and does not copy them. Nothing here depends on the guard's texts (§8).
- Base: me origin/master `f4882be1` (= `5def8520`, which the architect measured, plus one records commit touching
  `design/FOLLOWUPS.md` only). Cites are `@f4882be1` unless marked "patch".
- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
- Fold 1: coordinator rulings STOP-1..6 (process and placement; no new holder text beyond the texts the patch
  prints), folded by Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-08, from
  the coordinator brief `briefs/fold-me-clapecho-stops-1208.md`. No STOP is open in this document.
- Track: small fix, text only. No new flag, command or exit code. Every exit code is unchanged (64 usage, 32 IO,
  2 invalid input, 8 refused). Three new wording ids: MBG-W7 (clap usage errors), MBG-W8 (files named by their flag),
  MBG-W9 (value checks after the parse).
- Code shape: one architect patch, `/scratch/cache/arch-me-clapecho/logs/me-clapecho.patch` (1169 lines, sha256
  `fa63bfdb715a44487ce19e0b83becd4a6c61a2b6e5c347ec7cb83a18ff72927e`, re-measured; 11 files, +737/-72). Applied
  after the four residue patches in order (`me-residue`, `me-phrasesum`, `me-phraseres`, `me-flagslot`) on
  `f4882be1`: each `git apply` rc 0, total 11 files +1534/-96. The clapecho patch also applies **alone** on
  `f4882be1` (`git apply --check` rc 0): its hunks do not overlap the residue patches (§8).

## 1. The defects (measured by the architect on 5def8520 + the four residue patches)

The architect's probe (`scripts/echo_probe.py`, 62 argv slots x 25 tokens: the 5 residue-2 forms plus 20 random)
found 1025 of 1550 rows echoing the token (`/scratch/cache/arch-me-clapecho/logs/base-echo.log`). The sites, at
`f4882be1`:

1. **clap usage errors.** `clap_exit` (`crates/me-cli/src/main.rs:1230@f4882be1`) prints clap's error with
   `e.print()`. Every kind that holds user text echoes it: unrecognized subcommand, unexpected argument, invalid
   value, unexpected value, and the `-- x` tip. Callers: `:1191` (apply_root_options) and `:1292` (run). Example
   (base): `me bundel` prints `error: unrecognized subcommand 'bundel'`; a residue-2 form T in the first slot
   prints `error: unrecognized subcommand '<T>'`, rc 64.
2. **`--in` read errors**: `me: cannot read <path>: <err>` at `:1387` (converter), `:1526` (bundle), `:1645` (seal);
   `sysw pack --in` at `:4116` (`<path>: <err>`); the empty-file refusal names the path through
   `no_records_guard(take(records), Some(p))` at `:4121`.
3. **`sysw show FILE`** read: `me: <path>: <err>` at `:2891`.
4. **`--fill`**: `me: unknown --fill {other:?}; …` at `:2855`. **`--expect`**: `unknown --expect kind {word:?}; …` at
   `crates/me-cli/src/sysw/expect.rs:209@f4882be1`.
5. **Writes**: `write_out` (`:2088-2102`) prints `me: cannot write the output: <path>: <err>[. <path> is
   unchanged.|. Nothing was written.]`.
6. **Manifest is a plate**: `refuse_manifest_is_plate` (`:1831-1837`) prints both paths.
7. **`--preview` directory**: `:1923`, `:1940`, `:1950` print the directory path.

Kept, out of class (architect Q1): success lines that name a file `me` wrote (`me: wrote … to <path>`,
`me: wrote manifest to <path>`, the rendered-plate lines and the printed `me sysw show <FILE>` follow-up command).
The file exists under that name and the printed command must run as printed. Environment and discovered paths are
not argv.

## 2. Fix shape (transcribe `me-clapecho.patch`)

- `crates/me-cli/src/main.rs`:
  - `clap_exit(e, argv, removed)` (patch `:27-51`): a `use_stderr()` error prints `clap_error_text(e, argv,
    removed)`; help and version output is unchanged. Both callers pass the parsed argv; `run` passes `removed`, the
    index of the `ndef` verb word taken out before parsing (patch `:18-26`, `:255-273`).
  - New `me_grammar()` (patch `:56-84`): every command name, argument as clap renders it, `--long`, `-s` and possible
    value of `Cli::command()`.
  - New `argv_position(argv, removed, text, flag)` (patch `:86-122`): the position, on the command line as typed
    (`me` is 0, the `ndef` word counted), of the token clap quoted.
    - When more than one token matches, `argv_position` names the first one at which the argv cut just after it fails to parse with the error's own kind (`Cli::command().try_get_matches_from(&argv[..=i])`), so a text that was accepted earlier on the line is not named (reviewer I1: `me sysw show c.bin c.bin` names position 4). Code and rows: `design/FIX_me_argv_echo_class.I1.patch` (applied after `me-clapecho.patch`).
  - New `clap_error_text(e, argv, removed)` (patch `:124-250`): a kind with no user text whose every context is a
    declared name keeps clap's render byte for byte; anything else is rebuilt from the kind, declared names, numbers
    and clap's usage line (§4 MBG-W7). Suggestions and possible values are filtered to declared names.
  - `--in` read errors, `sysw show`, `--fill`, `write_out(path, flag, bytes)`, `refuse_manifest_is_plate(plate)`,
    `wire_previews` and `read_records` name the file by its flag (patch `:274-481`).
- `crates/me-cli/src/sysw/expect.rs:209`: the `--expect` text (patch `:482-494`).
- `mnemonic-io-lib` is NOT changed (it is vendored by tk and ms): `me` passes `Path::new("the --in file")` to
  `no_records_guard` (architect Q1, rejected alternative).
- Comments in the patch (the `clap_exit`, `write_out` and `refuse_manifest_is_plate` doc comments) are not
  holder-visible.

## 3. Spec delta

### 3.1 `design/SPEC_me_bundle_phaseB_preview.md:61@f4882be1` (in the patch)

Old:

    installed: `me: --manifest <M> is the same file as the plate preview <P>; write the manifest to a new name`,

New (two lines):

    installed: `me: --manifest names the same file as the plate preview <plate-N.ext> in the --preview directory; write the manifest to a new name`
    (neither typed path is printed: MBG-W8, architect-me-clap-echo-1208),

The next line, `exit 2.`, is unchanged by the patch (the code exits 8; see the proposed FOLLOWUPS line in §10).

### 3.2 `design/SPEC_constellation_cli_uniformity.md` §6d (not in the patch) (coordinator ruling STOP-2)

The architect gives one sentence "for the builder" (Q1, last bullet), verbatim:

> "Never echo the argument" covers every error path, clap's included; a file is named by its flag.

It goes as a new sub-bullet (two-space indent) directly under the `:851@f4882be1` bullet "**Never echo the
argument.** ...", quoted as written. Anchor: the line `- **Never echo the argument.** Report the CLASS and the
LENGTH, not the value.` and the next line `- Name the private channels: ...`.

Old (`:851-852`):

    - **Never echo the argument.** Report the CLASS and the LENGTH, not the value.
    - Name the private channels: `--in FILE`, `-` for stdin.

New (`:851-853`):

    - **Never echo the argument.** Report the CLASS and the LENGTH, not the value.
      - "Never echo the argument" covers every error path, clap's included; a file is named by its flag.
    - Name the private channels: `--in FILE`, `-` for stdin.

The residue PR changes §6d too, at `:896-898` (a different paragraph); this sub-bullet does not overlap it. The
bullet at `:928-930` is not changed.

### 3.3 `design/SPEC_systemwide_payloads.md:982,984@f4882be1` (not in the patch; coordinator ruling STOP-1)

This normative sentence quotes the write line this PR changes (`:982-984`; `:983` is unchanged). The new text is
the MBG-W8 write text exactly as the patch prints it (patch `:418-427`: `me: cannot write the output: the {flag}
file: {e}{tail}` with `. It is unchanged.` and `. Nothing was written.`), with `{flag}` = `--out` or `--manifest`.
Two substitutions, nothing else (the `exits 1` stays: it is stale, filed as `me-spec-file-error-exit-codes-stale`
in §10).

Old `:982`:

      `--manifest`) write that fails prints `me: cannot write the output: <path>: <error>` and exits 1. `me` then

New `:982`:

      `--manifest`) write that fails prints `me: cannot write the output: the <--out|--manifest> file: <error>` and exits 1. `me` then

Old `:984`:

      modification time, the line ends `. <path> is unchanged.`; if nothing was there and nothing is there now, it

New `:984`:

      modification time, the line ends `. It is unchanged.`; if nothing was there and nothing is there now, it

(`:983`, "looks at the path again: ...", and `:985`, "ends `. Nothing was written.`; ...", are unchanged.)

### 3.4 Other

- README (`README.md:137@f4882be1`): §5.1.
- `crates/me-cli/CHANGELOG.md` (`## [Unreleased]` is empty at `f4882be1`, `:8`; coordinator ruling STOP-4). Add
  under it, in the file's existing style (a `###` section, a bold lead, one entry; the 0.14.0 and 0.15.0 sections
  use `### Changed`, `### Added`, `### Fixed`):

      ## [Unreleased]

      ### Changed

      - **Usage and file errors no longer print argument text** (MBG-W7..W9). A usage error names the position
        of the argument, not its text (`error: unrecognized subcommand at position 1 (not echoed)`); a file error
        names the file by its flag (`me: cannot read the --in file: <error>`). Exit codes are unchanged.

  The `## [Unreleased]` line stays; the new lines follow it with one blank line between.

## 4. Printed texts and exit codes

Exit codes: all unchanged (clap usage 64; read and write failures 32, or the read error's own code via
`read_err_code`; empty `--in` 2; a `--preview` path that is not a directory, or cannot be scanned, 32;
manifest-is-a-plate and dirty `--preview` 8; `--fill` / `--expect` 64).

### MBG-W7: clap usage errors (patch `:124-250`)

A kind whose contexts hold only declared names keeps clap's text byte for byte, for example
`error: the argument '--hex' cannot be used with '--base64'`. Any other kind is rebuilt as:

| kind | old (base, clap) | new |
| --- | --- | --- |
| unrecognized subcommand | `error: unrecognized subcommand '<text>'` | `error: unrecognized subcommand at position <n> (not echoed)` |
| unexpected argument | `error: unexpected argument '<text>' found` | `error: unexpected argument at position <n> (not echoed)`; a declared `--flag` where it is not taken keeps `error: unexpected argument '<--flag>' found` |
| invalid value | `error: invalid value '<text>' for '<arg>'` | `error: invalid value for '<declared arg>' at position <n> (not echoed)`, plus `: <ParseIntError text>` or `: not in <a>..=<b>` |
| unexpected value | `error: unexpected value '<text>' for '<flag>' found; no more were expected` | `error: unexpected value for '<declared flag>' at position <n> (not echoed); no more were expected` |

Then come clap's `[possible values: …]` and `tip:` lines (declared names only), clap's usage line and
`For more information, try '--help'.` The position counts the argv as typed (`me` is 0; under `me ndef` the word
`ndef` counts, so the same error is one position further on).

The patch also prints three forms the architect's Q1 text and wording row do not list (patch `:173`, `:178-181`,
`:219-222`):
- ` (not echoed)` with no position, when the quoted token is not found in argv;
- `error: a value is required for '<arg>' but none was supplied` (or `… required but none was supplied` with no
  declared arg), for an empty invalid value;
- `error: <clap's kind text> (not echoed)` (or `the command line is not valid (not echoed)`), for any other kind with
  user text.
These are the architect's code and are transcribed as is. Coordinator ruling STOP-5: the WORDING_REVIEW row lists
every error text the patch prints, so these three are added to the MBG-W7 line of §4.1, as printed. The `for '<arg>'`
part of the invalid-value and unexpected-value texts (all forms, with or without a position) is left out when clap's
argument is not a declared name (patch `:169-175`, `:178-181`, `:215-222`).

Usability lost (architect, `logs/usability.log`): the typed text of a typo. `me bundel` now prints
`error: unrecognized subcommand at position 1 (not echoed)` with the same `tip: some similar subcommands exist:
'ndef', 'bundle'`, the usage line and rc 64. `me --hexx` keeps `tip: a similar argument exists: '--hex'`.

### MBG-W8: files named by their flag (patch `:274-481`)

| site @f4882be1 | old | new |
| --- | --- | --- |
| `:1387`, `:1526`, `:1645` | `me: cannot read <path>: <err>` | `me: cannot read the --in file: <err>` |
| `:4116` (`sysw pack --in`) | `me: <path>: <err>` | `me: cannot read the --in file: <err>` |
| `:4121` (empty `--in`) | `me: no records in <path>: pass them …` | `me: no records in the --in file: pass them …` (rest of the io-lib text unchanged) |
| `:2891` (`sysw show`) | `me: <path>: <err>` | `me: cannot read the FILE argument: <err>` |
| `:2101` (`write_out`) | `me: cannot write the output: <path>: <err>[. <path> is unchanged.\|. Nothing was written.]` | `me: cannot write the output: the <--out\|--manifest> file: <err>[. It is unchanged.\|. Nothing was written.]` |
| `:1832-1836` | `me: --manifest <M> is the same file as the plate preview <P>; write the manifest to a new name` | `me: --manifest names the same file as the plate preview <plate-N.ext> in the --preview directory; write the manifest to a new name` |
| `:1922-1925` | `me: preview directory <dir> is not a writable directory` | `me: the --preview directory is not a writable directory` |
| `:1939-1942` | `me: preview directory <dir> already contains plate artifacts (e.g. <name>); use an empty/clean directory` | `me: the --preview directory already contains plate artifacts (e.g. <name>); use an empty/clean directory` |
| `:1950` | `me: cannot scan preview directory <dir>: <err>` | `me: cannot scan the --preview directory: <err>` |
| `preview.rs` `EmptyOutput` (review I1) | `me: me-preview produced no usable render at <dir>/plate-N.ext: <reason>` | `me: me-preview produced no usable render for plate-N.ext in the --preview directory: <reason>` |
| `preview.rs` `Render` (review I1, secret row me91-preview-dir-bare) | `me: me-preview render failed (exit <c>): <sidecar stderr>` | `me: me-preview render failed for plate-N.ext in the --preview directory (exit <c>); its own message is not shown because it can name the directory` (`<c>` is the exit code or `signal`; the sidecar's stderr goes to `/dev/null`) |

`<plate-N.ext>` and `<name>` are file names `me` itself gave or found, not argv text.

Usability lost (architect-me91-preview-relay-1208): the sidecar's reason. With the shipped sidecar that is the
`write output: open <path>: <errno text>` line (its only path-bearing line) and `string does not fit any plate
mode` (measured on the built sidecar: a 603-character string renders, an 803-character one does not). A developer who needs the raw text sets `ME_PREVIEW_BIN` to a
wrapper that runs the real sidecar with its stderr sent to a file, or runs `me-preview render` directly; `me` gets
no flag or variable that relays it.

### MBG-W9: value checks after the parse

- `:2855`. Old: `me: unknown --fill "<text>"; want random, zeros or ones`. New:
  `me: unknown --fill value (not echoed); want random, zeros or ones`.
- `sysw/expect.rs:209`. Old: `unknown --expect kind "<text>"; want one or more of <vocabulary><notes>`. New:
  `unknown --expect kind (not echoed); want one or more of <vocabulary><notes>` (the address, passphrase and text
  notes are kept).

### Guard interaction (architect Q1)

`argv_secret_guard` (MBG-W1..W6, as the residue PR leaves it) still runs first and is unchanged; its refusals at 8
and their purge advice stand. The formatter makes the guard's comment "the argument parser must not be allowed to
echo it back" true for every token the guard does not classify: the residue-2 forms now fail closed at 64, with no
echo and no purge advice. Rejected by the architect: a purge block for long tokens; toolkit-style "argument N (L
characters)"; patching `mnemonic-io-lib`.

### 4.1 Proposed WORDING_REVIEW entry (listed, not committed)

Master list: mnemonic-refugium `design/WORDING_REVIEW.md` (origin/master `2d53af0a5`; the MBG-W1..W3 entry is at
`:3024-3027`). Direct-pushed after this PR merges, after the residue PR's entries. The architect's row, verbatim, with one addition to the MBG-W7 line (the second sentence from the end; coordinator
ruling STOP-5: the three printed forms the architect's row left out, marked `[STOP-5 addition]`):

    ### architect-me-clap-echo-1208, me (3 wording families added, MBG-W7..W9; 1 changed: the T6 write-error line and the P1c manifest line name the file by its flag; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
    - **MBG-W7** (new; me clap usage errors, every kind whose context holds argument text: unknown argument, unknown subcommand, invalid value, unexpected value; exit 64; wording is mr's, errata E47; source: coordinator agent-reports/architect-me-clap-echo-1208.md Q1; status: DECIDED by the architect, 2026-12-08): > "error: unexpected argument at position <n> (not echoed)" / "error: unrecognized subcommand at position <n> (not echoed)" / "error: invalid value for '<declared arg>' at position <n> (not echoed)[: <std integer parse reason>]" / "error: unexpected value for '<declared flag>' at position <n> (not echoed); no more were expected"; then clap's possible values and tips when they name only declared names, clap's usage line, and "For more information, try '--help'." A declared --flag given where it is not taken keeps "error: unexpected argument '<flag>' found"; a kind whose contexts are all declared names keeps clap's text byte for byte. [STOP-5 addition] When the quoted token is not found in the argv, the position is left out and the text ends "(not echoed)": "error: unexpected argument (not echoed)" / "error: unrecognized subcommand (not echoed)" / "error: invalid value for '<declared arg>' (not echoed)[: <std integer parse reason>]" / "error: unexpected value for '<declared flag>' (not echoed); no more were expected" (the "for '<arg>'" part is left out where clap's argument is not a declared name). An empty invalid value prints "error: a value is required for '<declared arg>' but none was supplied" (or "error: a value is required but none was supplied"). Any other kind with user text prints "error: <clap's kind text> (not echoed)" (or "error: the command line is not valid (not echoed)"), then the same possible values, tips, usage line and "For more information, try '--help'."
    - **MBG-W8** (new, and CHANGES FIX_me_output_integrity T6/P1c lines; me file errors; source: as above; status: DECIDED by the architect, 2026-12-08): > "me: cannot read the --in file: <error>" / "me: cannot read the FILE argument: <error>" (sysw show) / "me: no records in the --in file: pass them …" / "me: cannot write the output: the <--out|--manifest> file: <error>[. It is unchanged.|. Nothing was written.]" / "me: --manifest names the same file as the plate preview <plate-N.ext> in the --preview directory; write the manifest to a new name" / "me: the --preview directory is not a writable directory" / "me: the --preview directory already contains plate artifacts (e.g. <name>); use an empty/clean directory" / "me: cannot scan the --preview directory: <error>"
    - **MBG-W9** (new; me value checks after the parse; source: as above; status: DECIDED by the architect, 2026-12-08): > "me: unknown --fill value (not echoed); want random, zeros or ones" / "me: unknown --expect kind (not echoed); want one or more of <vocabulary>[<the existing address/passphrase/text notes>]"

## 5. Lockstep

### 5.1 me's own texts (all in the patch)

- `README.md:137@f4882be1`. Old: "… A file name is not covered: it is saved in shell history and printed in messages
  like any other argument, so never put key material in a file's name. …" New: "… A file name is not covered: it is
  saved in shell history, and an output file's name is printed when it is written (an error names a file by its
  flag), so never put key material in a file's name. …" (patch `:9-10`; the rest of the paragraph is unchanged).
- `design/SPEC_me_bundle_phaseB_preview.md:61`: §3.1.

### 5.1a Lockstep edits that are NOT in the patch (coordinator rulings STOP-1, -2, -4; the builder makes them)

- `design/SPEC_systemwide_payloads.md:982`, `:984`: §3.3 (STOP-1).
- `design/SPEC_constellation_cli_uniformity.md:851`: the new sub-bullet of §3.2 (STOP-2).
- `crates/me-cli/CHANGELOG.md` `[Unreleased]`: §3.4 (STOP-4).
- `scripts/fix-me-output-integrity-gate.sh` (patch `:1145-1169`):
  - o1 (`:90`). Old `lastis o1 'me: cannot write the output: F.bin: File too large (os error 27). F.bin is unchanged.'`;
    new `lastis o1 'me: cannot write the output: the --out file: File too large (os error 27). It is unchanged.'`.
  - o2 (`:93`). Old `… 'me: cannot write the output: nodir/x.bin: No such file or directory (os error 2). Nothing was
    written.'`; new `… 'me: cannot write the output: the --out file: No such file or directory (os error 2). Nothing
    was written.'`.
  - o7 (`:95`). Old `lastis o7 'me: cannot write the output: /dev/stdout: File too large (os error 27)'`; new
    `lastis o7 'me: cannot write the output: the --out file: File too large (os error 27)'`.
  - p1text (`:98`). Old `p1text() { echo "me: --manifest $1 is the same file as the plate preview $2; write the
    manifest to a new name"; }`; new: a comment line `# MBG-W8 (architect-me-clap-echo-1208): neither typed path is
    printed; $1 stays so each row reads as before.` and `p1text() { echo "me: --manifest names the same file as the
    plate preview ${2##*/} in the --preview directory; write the manifest to a new name"; }`.
  - Architect's runs: `--cli` FAIL on base (`logs/oi-gate-base.log`, e.g. p4, p7), PASS on the fix
    (`logs/oi-gate-fix.log`).
- `--help` (all 9 commands) and `gui-schema`: byte-identical (architect Q2, 10 of 10). No help string changes.

### 5.2 Toolkit manual: no change (confirmed)

`git -C mnemonic-toolkit grep` at tk origin/master `3c0d2abe` over `docs/` for every old text in §4 (`me: cannot
read`, `cannot write the output: <path>`/with a path, `same file as the plate preview`, `preview directory`,
`cannot scan`, `unknown --fill`, `unknown --expect kind`, `unrecognized subcommand`, `unexpected argument`, `invalid
value`): one hit, `docs/manual/src/40-cli-reference/48-me.md:406`, the stdout line `me: cannot write the output:
<error>`, which this PR does not change. `48-me.md` quotes otherwise only success lines (architect: `:87`, `:130`,
`:216`, `:347`). No tk PR. The residue PR's own tk companion PR (its §5.2) is unaffected.

## 6. RED rows (the architect's run; cited, not re-run)

Architect's tree: me `5def8520` + the four residue patches (tree `9bebf382`), the patch's tests applied and its
`src` hunks not; toolchain 1.85.0, the standard cargo env; workspace nextest. Log
`/scratch/cache/arch-me-clapecho/logs/red-ws.log`: `Summary [ 34.589s] 1035 tests run: 1010 passed, 25 failed, 2
skipped`. The 25 = 5 of the 6 new tests + the 20 changed pins (§7).

Builder's RED command (on the residue PR's final head, tests of this patch only):

    git apply --include='crates/me-cli/tests/*' /scratch/cache/arch-me-clapecho/logs/me-clapecho.patch
    cargo nextest run --locked --workspace --no-fail-fast

| # | test (new, `crates/me-cli/tests/no_argv_echo.rs`) | RED (pasted from red-ws.log) | expected after the fix |
| - | --- | --- | --- |
| 1 | `the_phrase_residue_forms_are_never_printed_back_in_any_slot` | `185 of 185 rows:`; first `me {T} with T = "abnadon abandon … about": rc Some(64), echoed true, wrote []: error: unrecognized subcommand 'abnadon abandon … about'` | 5 forms x 37 slots = 185 rows; none echoes the form or any 12-character window of it (case-insensitive), none exits 0, none writes a file |
| 2 | `no_argument_me_rejects_is_printed_back` | `seed 0x1208c1a9ec40: 883 of 888 rows:`; first `me {T} with T = "zqxPp@wwYNK8 tq": rc Some(64), echoed true, wrote []: error: unrecognized subcommand 'zqxPp@wwYNK8 tq'` | 24 xorshift tokens x 37 slots = 888 rows, same three conditions |
| 3 | `a_parse_error_names_the_position_and_never_the_text` | panics at `no_argv_echo.rs:263`: `error: unrecognized subcommand 'zqhunter2'` | 11 exact texts, e.g. `me zqhunter2` -> `error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: me [OPTIONS] [COMMAND]\n\nFor more information, try '--help'.\n`; `me sysw pack --as pack` -> `error: invalid value for '--as <descriptor\|md1>' at position 4 (not echoed)\n  [possible values: descriptor, md1]\n…`; `me seal --iterations=zqhunter2` -> `… at position 2 (not echoed): invalid digit found in string`; `me ndef --hex zqhunter2` -> `error: unexpected argument at position 3 (not echoed)`; all rc 64 |
| 4 | `a_file_or_value_me_cannot_use_is_named_by_its_flag` | panics at `:329`: got `me: cannot read zqhunter2 abandon abandn: No such file or directory (os error 2)`, want `me: cannot read the --in file: No such file or directory (os error 2)` | the MBG-W8/W9 read, `sysw show`, `--fill`, `--expect` and write rows, exact text and code |
| 5 | `a_preview_directory_me_cannot_use_is_named_by_its_flag` | panics at `:383`: left `me: preview directory zqhunter2 abandon abandn is not a writable directory\n`, right `me: the --preview directory is not a writable directory\n` | the three `--preview` rows, including a 0300 directory: `me: cannot scan the --preview directory: Permission denied (os error 13)\n`, rc 32 |
| 6 | `a_parse_error_that_quotes_only_declared_names_keeps_claps_text` | PASSES on base by design (negative pin) | `me --hex --base64` and `sysw pack --in a --in b` keep clap's text byte for byte |

The 20 changed pins fail on the old texts (e.g. `o1` panics at `bh1119_me_output_integrity.rs:361` on `me: cannot
write the output: F.bin: … F.bin is unchanged.`; `p1` at `:537` on `me: --manifest p/plate-1.svg is the same file as
the plate preview p/plate-1.svg; …`; `cli.rs:719` on `me: preview directory /scratch/… already contains …`;
`closed_stdio.rs:107` on `… /dev/stdout: Bad file descriptor (os error 9)`; `exit_digits.rs:164`).

Plants (architect, `logs/plants.log`, 9 test binaries): 20 plants, 18 killed, 2 ruled equivalent (P3 no declared
filter on InvalidArg; P4 no filter on suggestions or possible values; clap_builder 4.6.0 sets those from grammar
only, and both filters are kept so a later clap change fails closed).

Reviewer I1 rows (added to `a_parse_error_names_the_position_and_never_the_text` in `no_argv_echo.rs` by `FIX_me_argv_echo_class.I1.patch`): `me sysw show c.bin c.bin` expects `error: unexpected argument at position 4 (not echoed)` and `me ndef --hex --in a.txt a.txt` expects `error: unexpected argument at position 5 (not echoed)`. RED on `me-clapecho.patch` alone: positions 3 and 4 (coordinator agent-reports/review-fixdoc-me-clapecho-1208.md, /scratch/cache/rv-me-clapecho/fix-I1-red.log); GREEN with the I1 patch: 1035 passed, 2 skipped.

### 6.1 GREEN (architect)

`logs/green-ws.log`: `Summary [ 34.553s] 1035 tests run: 1035 passed, 2 skipped` (pre-existing `#[ignore]`).
clippy `--all-targets -D warnings` rc 0; clippy `--lib --no-default-features` rc 0; `cargo test --doc` rc 0;
`cargo fmt --check` rc 0; `ci/code-docs-check.sh` rc 0. Echo probe on the fix (`logs/fix-echo.log`): 175 of 1550
rows echo, all rc 0 success lines (out of class); every error row 0. Doc argvs (`logs/doc-probe.log`): 1333 run,
rc differs 0, stdout differs 0; stderr differs on 916 rows, all at rc 64 or 32. Not run by the architect: the Go
oracle, OTP e2e, macOS/Windows legs.

## 7. Tests

- New file `crates/me-cli/tests/no_argv_echo.rs` (patch `:710-1130`, 415 lines): the six tests of §6, helpers `me`,
  `run_in`, `echoes`, `bad_rows`, `residue_forms`, `args`, consts `MD1`, `SLOTS` (37 slots), `FOOTER`.
- The 20 tests that change (all fail RED, pass GREEN):
  - `crates/me-cli/tests/bh1119_me_output_integrity.rs` (17): `o1_pack_failed_overwrite_says_unchanged`,
    `o2_pack_missing_dir_says_nothing_was_written`, `o3_pack_failed_new_file_leaves_nothing`,
    `o4_pack_read_only_dir_says_unchanged`, `o5_converter_out_missing_dir`, `o6_bundle_manifest_missing_dir`,
    `o7_stdio_alias_onto_a_file_names_no_state`, `o8_seal_out_missing_dir`, `o9_pack_out_device_names_no_state`
    (each pins the MBG-W8 write line); `p1_manifest_is_svg_plate_refused`, `p2_manifest_is_png_plate_refused`,
    `p3_manifest_dot_slash_spelling_refused`, `p4_manifest_symlink_to_plate_refused`,
    `p5_manifest_through_dir_symlink_refused`, `p6_manifest_hard_link_at_plate_name_refused`,
    `p7_manifest_on_plate_refused_without_sidecar`, `p10_manifest_alias_made_during_render_refused` (through the
    changed helper `p1_text`, `:523-525@f4882be1`).
  - `crates/me-cli/tests/cli.rs`: `preview::dirty_preview_dir_refused_exit_8` (`:700@f4882be1`): asserts the flag text
    and that the path is absent.
  - `crates/me-cli/tests/closed_stdio.rs`: `closed_stdout_out_dev_stdout_fails` (`:102`, assertion `:105-111`): `the --out file`.
  - `crates/me-cli/tests/exit_digits.rs`: `a_failed_write_is_io_thirty_two` (`:147`, assertion `:162-173`): `the --out file`, plus a
    no-path assertion.
- Helper changed, no test fails on base: `crates/me-cli/tests/ndef_verb.rs` `assert_agree` (`:35-53`) compares stderr
  with each "at position N" of the `ndef` run read as N-1 (new helper `one_position_back`).
- Unchanged and passing: `cli_arg_contract.rs:325` (MissingRequired), `seal_cli`, `dash_stdin`, `sysw_cli`
  (`:55` contains "unknown --fill", still a substring), `expect_kinds`, `argv_secret_guard`.
- Order (the three §5.1a edits go in the GREEN commit): one RED commit (the patch's test hunks, `cargo fmt`), then one GREEN commit (its `src`, README, spec and
  gate-script hunks, `cargo fmt`).

## 8. Build order

1. Start from the residue PR's **final** head (after its fold and after any change by architect-me-residue-w3w4-1208),
   with its four patches applied as its own FIX doc says.
2. This PR's hunks are the whole of `me-clapecho.patch` plus `FIX_me_argv_echo_class.I1.patch` (reviewer I1) plus the three §5.1a edits (the SPEC_systemwide_payloads
   sentence, the SPEC_constellation_cli_uniformity sub-bullet, the CHANGELOG entry) and nothing else: README.md, `crates/me-cli/src/main.rs`
   (`apply_root_options`, `clap_exit` and the three new functions, `run`, `run_bundle_cli`, `run_seal_cli`,
   `refuse_manifest_is_plate`, `wire_previews`, `write_out`, `run_sysw`, `read_records`, `emit`),
   `crates/me-cli/src/sysw/expect.rs`, the five changed test files, the new `no_argv_echo.rs`,
   `design/SPEC_me_bundle_phaseB_preview.md`, `scripts/fix-me-output-integrity-gate.sh`.
3. No overlap with the residue PR: its four patches change `main.rs` in the two `--allow-argv-secret` help strings
   and the guard functions, all above `apply_root_options` (`:1191@f4882be1`), and `argv_secret_guard.rs`; this
   patch's first `main.rs` hunk is in `apply_root_options`. Measured: `me-clapecho.patch` applies on
   `f4882be1` both alone and after the four (rc 0). A guard change by the w3w4 architect cannot break these tests
   textually: `bad_rows` fails a row only on an echo, rc 0 or a written file, so a token the guard newly refuses at 8
   still passes (the MBG refusals do not print the token).
4. If the residue head moves, re-run `git apply --check` of this patch on it; a conflict is a rebase, not a fold.

## 9. Review class

`coordinator/scripts/review-class.sh <wt> origin/master` with the patch as a scratch commit (then reset): `C other
production (2 files): crates/me-cli/src/main.rs, crates/me-cli/src/sysw/expect.rs`; `D tests/docs/evidence (9
files)`; the script suggests one Sonnet slice. Class **A** by judgement, overriding upward: it changes holder-facing
error text on every usage-error and file-error path (three wording ids), and it decides what of the argv is printed on
the secret-handling path (it closes a secret I). Review: an Opus slice on `clap_error_text` and `argv_position`
(that no context outside the declared grammar is printed, that a later clap kind fails closed, positions under `me
ndef` and `--name=value`), plus a Sonnet static read of the MBG-W8/W9 sites and the changed pins.

## 9a. Prior rulings this changes (record; nothing edited in place)

4 prior rulings changed (the architect counted 3; coordinator ruling STOP-3). The architect names, as superseded
texts: `FIX_me_output_integrity` T6 and its o-rows, and the P1c manifest text. All four overlaps found by grep at
`f4882be1`, recorded here as prior texts this PR changes:

1. `design/FIX_me_output_integrity.md` **S1f** (`:105`): "clap usage errors keep clap's stderr text and exit 2."
   MBG-W7 replaces the text for every kind with user text (the exit code is 64 since the exit-digit change).
2. `design/FIX_me_output_integrity.md` **T6** write line and its rows: `:124-126`, `:159-163`, `:170-174`, o1-o9 at
   `:233-241`. MBG-W8 replaces `<path>` with `the <--out|--manifest> file` and `. <path> is unchanged.` with
   `. It is unchanged.`
3. **P1c** manifest text (bh-me-I10): `FIX_me_output_integrity.md:165`, `:181`, p-rows `:242-251`;
   `SPEC_me_bundle_phaseB_preview.md:61` (changed in this PR, §3.1).
4. `design/SPEC_me_preview_hardening.md` A1 (`:37-38`): "with a message naming the directory". MBG-W8 names it by
   its flag.

The four are recorded as found (S1f, T6, P1c, preview-hardening A1). `SPEC_systemwide_payloads.md:982-984` is a
fifth quoted text, changed by the spec delta of §3.3 (STOP-1), not a ruling. Nothing is edited in place in the four
prior documents.

## 10. FOLLOWUPS (proposed, listed, not committed in this PR)

Closing rows (coordinator `status/secret-criticals.md`, closed when this PR merges): `me-argv-guard-phrase-residue-2`,
`me-error-path-echo`, and the engrave half of `tk-bare-positional-clap-echo`. None has a line in me's
`design/FOLLOWUPS.md` at `f4882be1` (grep: 0 hits), so no closing FOLLOWUPS line is needed there.

The architect's four lines (`logs/proposed-followups.md`, verbatim; `followups-lint.py` rc 0, re-run):

    - [ms-clap-error-argv-echo-class] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-clap-echo-1208.md refs=ms-unquoted-phrase-argv repo=mnemonic-secret :: ms prints clap's parse error verbatim (crates/ms-cli/src/main.rs:290@9009cd2, e.print()), so every argv token the guard does not classify (a phrase with words off the list, cut or glued words) is printed back at exit 64; ms 0.23.0 `ms zqhunter2abandon` prints `error: unrecognized subcommand 'zqhunter2abandon'`. Close the class as me does (MBG-W7, mr clap_message_for wording): name the position, never the text.
    - [mk-clap-error-argv-echo-class] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-clap-echo-1208.md repo=mnemonic-key :: mk prints clap's parse error verbatim (crates/mk-cli/src/main.rs:101-120@b0a4fbe, e.print()), so every argv token the guard does not classify is printed back at exit 64; mk 0.19.0 `mk zqhunter2abandon` prints `error: unrecognized subcommand 'zqhunter2abandon'`. Close the class as me does (MBG-W7): name the position, never the text.
    - [md-clap-error-argv-echo-class] status=open grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-clap-echo-1208.md repo=descriptor-mnemonic :: md prints clap's parse error verbatim (crates/md-cli/src/main.rs:944-952@f3d27df4, e.print()), so every argv token the guard does not classify is printed back at exit 64; md 0.23.0 `md zqhunter2abandon` prints `error: unrecognized subcommand 'zqhunter2abandon'`. Close the class as me does (MBG-W7): name the position, never the text.
    - [me-write-error-wording-constellation-split] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-me-clap-echo-1208.md repo=mnemonic-engrave :: me now names a file it cannot write by its flag (`me: cannot write the output: the --out file: <error>. It is unchanged.`, MBG-W8) while md, ms and mk print `cannot write the output: <FILE>: <error>. <FILE> is unchanged.`; the constellation wording diverges until the three adopt the flag form with the class fixes above.

One more, from this document (lint rc 0):

    - [me-spec-file-error-exit-codes-stale] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-me-clapecho-1208.md repo=mnemonic-engrave :: three me specs still give the pre-exit-digit codes for file errors: design/SPEC_systemwide_payloads.md:980-982@f4882be1 says a failed write exits 1 (me exits 32), design/SPEC_me_bundle_phaseB_preview.md:62@f4882be1 says the manifest-is-a-plate refusal exits 2 and design/SPEC_me_preview_hardening.md:37@f4882be1 says a dirty --preview directory is EXIT_USAGE (2) (both exit 8, EXIT_REFUSED); the code and tests are right, the sentences are stale.

Target files (coordinator ruling STOP-6; direct-pushed by the coordinator, not in this PR). Each line goes to the
`design/FOLLOWUPS.md` of the repo its own `repo=` key names:

| line | target repo (`repo=`) |
| --- | --- |
| `ms-clap-error-argv-echo-class` | `mnemonic-secret` |
| `mk-clap-error-argv-echo-class` | `mnemonic-key` |
| `md-clap-error-argv-echo-class` | `descriptor-mnemonic` |
| `me-write-error-wording-constellation-split` | `mnemonic-engrave` (this repo) |
| `me-spec-file-error-exit-codes-stale` | `mnemonic-engrave` (this repo) |

The rows are already routed to architect-tools-clap-echo-1208.

## 11. Open points

None. The six points the author reported as STOP-1..6 were ruled by the coordinator and folded: STOP-1 (§3.3, §5.1a),
STOP-2 (§3.2, §5.1a), STOP-3 (§9a), STOP-4 (§3.4, §5.1a), STOP-5 (§4, §4.1), STOP-6 (§10).
