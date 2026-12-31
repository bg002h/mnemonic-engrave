# FIX_stdio_contract: me stdio contract (§6j J3, J4, J6, J8)

Small-fix track. Repo mnemonic-engrave, branch `fix/stdio-contract-me-1209` from master `5b8cc898` (after me#94 and
me#95). Crate `me-cli` (`src/main.rs`). No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09.

Sources that bind:
- `design/SPEC_constellation_cli_uniformity.md` §6j (the script contract, `### 6j` at line 1444) and §6h at master
  `5b8cc898` (the §6j text merged by me#95, `e2e3d2e2`). Rules used: J3, J4, J6, J8.
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §D item 2 (me) and its §B rows 16, 17, 22, 31, 34,
  35, 38, 44.
- Precedent (same contract, landed): mnemonic-secret `design/FIX_stdio_contract.md` at ms#72 (`a620e156`); its
  structure and rows runner are followed here.

**Scope.** J6 `--out -` (architect row 31); J8 in==out (row 34) and the replace notice (row 35); J4 BOM (row 22);
J3 terminal hint (row 16). **Dropped, already fixed on master** (measured, ruling 2 of 2026-12-09; output in §1):
row 38 (J9 `me sysw show` path, me#91). **Reversed by the owner ruling of 2026-12-09:** row 17 (J3 `sysw pack`
echo-off, me#92 `45500058`), see the ruling below. **Out of scope:**
row 44 (J12, the `--passphrase-ask` remedy) and anything that needs `--passphrase-exact`; they move to the
passphrase-convention `me` unit (ruling 1 of 2026-12-09). This fix never touches the payload passphrase.

The same rules reach further on `me` than the architect's rows, and the rows here cover it (each extension is a
D-row below and is logged in §8): J6 holds for every `--out` (the converter and `ndef`, `seal`, `sysw pack`, `sysw
wipe`), J8 for every output file that can be an input (`--out` and `bundle --manifest`), J4's BOM for every text
reader that refuses one today (the converter, `bundle`, `seal`), and J3 for every stdin read (the converter,
`bundle`, `seal`, `sysw pack`, `sysw show -`, `sysw show --path-stdin`): the hint line only.

**Ruling (Brian, 2026-12-09, verbatim):** "A user must be able to see a seed they type anywhere and everywhere. Otherwise they will make a mistake." Binding memory: coordinator
`memory/seed-input-always-visible-1209.md`. So **no `me` read turns echo off**: what is typed is shown, `sysw pack`
included (me#92's echo-off is reversed, D10), and §6j J3's echo-off clause is amended for seeds (spec delta §3.3).
The four secret rows that called an echo-on seed read a defect are withdrawn, `wontfix@brian-2026-12-09` (§8). Only
a passphrase read keeps echo off, and this fix touches none (`--passphrase-ask`, `rpassword`, is unchanged).

Toolchain: `$HOME/.cargo/bin` first in PATH (cargo 1.97.0-nightly as installed; the repo has no
`rust-toolchain.toml`), `$HOME/.local/go/bin` on PATH, `git submodule update --init`, `--locked`, `cargo nextest
run`, never `--release`.

**No STOP is open.** Every point §6j leaves to the tool is decided in §2 (D-rows); each holder-visible wording is
listed for WORDING_REVIEW in §8.

## 1. The defect (measured at 5b8cc898)

Rows refer to §5; full output in the appendix.

- **J6.** `--out -` creates a file named `-` (mode 0600) on `sysw pack` (R1-R3: the card says `re-print it with: me
  sysw show ./-`, stdout empty), the converter and `ndef` (R4, R5: `me: wrote 32 NDEF bytes to -`, exit 0), `seal`
  (R6, R7: `me: wrote 512 bytes to -`, then `load:  picotool load --verify ./-`) and `sysw wipe` (R8: stdout 0
  bytes against 65536). At a terminal, `sysw pack --out -` writes the file where omitting `--out` refuses the
  terminal (R10 against O10).
- **J8 same file.** `--in F --out F` replaces the input on `sysw pack` (R20 sealed, R21, R22 through a symlink),
  the converter (R24), `seal` (R25); `bundle --in F --manifest F` replaces the input with the manifest (R26). All
  exit 0.
- **J8 replace notice.** Replacing an existing `--out` or `--manifest` file prints nothing about it (R30-R35,
  R37-R40).
- **J4 BOM.** One leading U+FEFF fails `bundle` on stdin and `--in` (R50, R51, architect row 22: `me: cannot
  classify input: unrecognized HRP …`, exit 2), the converter (R52, R53: `me: unrecognized HRP …`, exit 2) and
  `seal` (R54, R55: `me: record 0 (records count from 0) in the secret section: unrecognised record:
  unrecognized HRP …`, exit 2). `sysw pack` already strips it (R58, pin).
- **J3.** At a terminal, `bundle`, the converter, `ndef`, `seal`, `sysw show -` and `sysw show --path-stdin` wait
  with no line (R60-R64, R69, R70); `seal`, the converter, `bundle` and `sysw show -` show what is typed (R65-R67,
  R73: the marker reaches the terminal, 1), which the ruling of 2026-12-09 keeps (pins). `sysw pack` prints `me:
  reading records from stdin, one per line — end with Ctrl-D. (Or pass them with --in FILE, or on argv.) (typing is
  hidden)` (me#92) and hides what is typed (D17 prints `0`, E4 prints `1`), against the ruling; the line does not
  match J3's form `reading <what> from stdin — end with Ctrl-D` nor its ruled `(Or give it with --in FILE.)` (R68),
  and the same line under `--as` names records, not the descriptor it reads (R74).
- **J6 with an encoding flag.** On the converter, `--out -` beside `--stdout`, `--hex` or `--base64` is still a clap
  conflict (`error: the argument '--out <FILE>' cannot be used with '--hex'`, exit 64), where §6j J6 makes it that
  encoding to stdout (X1, X2; the oracles OX1, OX2 exit 0). The cause is `conflicts_with_all = [.., "out"]` on the
  three flags (`main.rs:44, 47, 50`), judged inside `Cli::try_parse_from` before `apply_root_options` runs.
- **J4 CRLF.** `seal` refuses a CRLF record file (R57: exit 2), where §6j J4 says `me` records tolerate CRLF and
  `sysw pack` accepts it.

**Re-measure (ruling 2: rows 16, 17, 22, 31, 34, 35, 38 on `me 0.15.0` built at 5b8cc898).**
- row 16: RED (R60-R64; `me bundle` and `me --hex` at a terminal wait silently, `timeout` rc 124).
- row 17: **reversed by the ruling, not dropped.** me#92 turned echo off; measured (D17): `(sleep 1; printf
  'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw pack' /dev/null 2>/dev/null | grep -c zzsecretzz`
  prints `0` (GREEN `1`), and E4 (`… 'me sysw pack --no-passphrase --out a.bin' … | grep -c 'typing is hidden'`)
  prints `1` (GREEN `0`).
- row 22: RED (R50: rc 2, `me: cannot classify input: unrecognized HRP (expected md, mk, ms, or mt; the text
  before the first '1' is not shown, because it may be secret)`).
- row 31: RED (R1: `0`, `a file ./- exists`).
- row 34: RED (R20: exit 0, the input replaced by a sealed container; R21 the same unsealed).
- row 35: RED (R30: `0`).
- row 38: **fixed by me#91, dropped.** Measured (D38): `me sysw show /nonexistent 2>&1 | grep -c /nonexistent`
  prints `0`; `me sysw show /nonexistent` exits 32 with `me: cannot read the FILE argument: No such file or
  directory (os error 2)`.

## 2. The rule (decided here; every point is in a RED row)

`<D>` below is the J8 refusal: `me: the <out> file and the --in file are the same file (the same path, a symlink
or a hard link), and me does not write into a file it reads its input from. Write to a new name.`, <out> being
`--out` or `--manifest`.

### J6 `--out -`

D1. An `--out` whose value is exactly the one byte `-` is "no `--out`" on the converter (`me`, `me ndef`), `sysw
    pack` and `sysw wipe` (on the converter this includes `--out -` with `--stdout`, `--hex` or `--base64`: that
    encoding to stdout, X1 = OX1, X2 = OX2): stdout, every stderr line, every gate (world-readable, terminal) and the exit code are
    those of the same command without `--out` (R2 = O2, R3 = O3, R4 = O4, R5 = O5, R8 = O8, R10 = O10), and the
    `sysw pack` card says `re-print it with: me sysw show <the file you just wrote>` (R1). For the converter that
    means `me --out -` alone is the existing "choose an output mode" refusal, exit 64 (R4): §6j J6 maps `--out -`
    to no `--out`, and the converter's stdout modes stay `--stdout`, `--hex` and `--base64`. `./-` and every other
    value is a path, as today (R9, pin). No file `-` is created. `me` has no `--json`, so J6's `--json` refusal has
    no case here.
D2. The mapping runs in `apply_root_options` after the root-option merges (so `me --out - seal` and `me seal --out
    -` are one case, R7) and before `seal`'s `--out` requirement; for the bare converter it runs before that
    function's early return. A root `--out -` with a different leaf `--out` stays the existing "given before and
    again after, with a different value" refusal, because the merge compares the values as typed.
    The converter's `--out`/encoding conflict moves out of clap (X1, X2; the patch shape was built and run by the
    reviewer, `agent-reports/review-fixdoc-me-stdio-1209.md` I-2): (i) `"out"` is removed from the three root
    `conflicts_with_all` lists (`main.rs:44`, `:47`, `:50`); lines 107-113 stay (`ndef` is rewritten to bare `me`
    before parsing, so only `ndef --help` parses them). (ii) In `apply_root_options`, after D1 has mapped a `-` to
    `None` and before the `None => return Ok(())` arm: if the command is the converter, `cli.out` is `Some` and any
    of `cli.stdout`, `cli.hex` or `cli.base64` is set, argv is re-parsed with the conflicts restored and its clap
    error returned, exactly as the `seal` requirement does at `main.rs:2004-2013`: `Cli::command()` with
    `.mut_arg("stdout", |a| a.conflicts_with_all(["hex", "base64", "out"]))`, `.mut_arg("hex", |a|
    a.conflicts_with_all(["base64", "out"]))`, `.mut_arg("base64", |a| a.conflicts_with_all(["hex", "out"]))`, then
    `try_get_matches_from_mut(argv)` and `Err(clap_exit(&e, argv, None))`. This keeps today's text and exit 64 for
    `me --out x --hex` (X4: no file `x`, `Usage: me --out <FILE>`) and `me --hex --out x` (X5: `error: the argument
    '--hex' cannot be used with '--out <FILE>'`, `Usage: me --hex`), and `--stdout --out x` still conflicts.
D3. `seal` needs `--out FILE` (its UF2 never goes to stdout), so `seal` with `--out -` is refused, judged from argv
    before anything is read, exit 64 (USAGE): `me: seal needs --out FILE: the UF2 is never written to stdout (--out
    - is stdout and does not count)` (R6, R7). This is J6's "a verb … that requires `--out FILE` refuses `--out -`
    with exit 64 and its existing text, widened": `seal`'s existing text is clap's missing-argument text, which
    cannot be widened, and mapping `-` to none and re-parsing argv (today's requirement check, `main.rs:2004-2013`)
    would find `--out` present and exit 64 with no line at all. Spec delta §3.3 adds `me seal` beside `ms hashlock
    --random` in J6.
D4. `bundle --manifest -` sends the manifest to stdout, just like omitting the flag.
    Use `--manifest ./-` to write a file named `-`.
D5. `--out --allow-argv-secret` already fails at clap with `error: a value is required for '--out <FILE>' but none
    was supplied` (measured, exit 64): `me`'s argv guard refuses and never substitutes a `-` placeholder, so ms's
    D4 has no `me` case.

### J8 same file, replace notice

D6. (2026-12-27: `sysw pack --out` that is a `--parent` file is refused the same way, 8, before the records are read.) An output file that is the same file as the `--in` file (`same_file(Endpoint::Path(out), &[Endpoint::Path(in)])`
    of `mnemonic_io_lib::write`, already imported at `main.rs:3050`: the same path, a symlink or a hard link) is
    refused with exit 8 (REFUSED) and `<D>` on stderr, before the input is read: `sysw pack --in F --out F` (R20
    sealed, R21, R22 symlink, R23 hard link), the converter `--in F --out F` (R24), `seal --in F --out F` (R25),
    `bundle --in F --manifest F` (R26, <out> `--manifest`). The input file is unchanged. `--in -` (stdin) is never
    compared (R27: exit 0, the file is replaced and D7's line printed); argv records have no file. Order: each verb
    checks it immediately before its input read, after every check that precedes the read today, so no other
    refusal moves (the converter after its output-mode check, `seal` after its `--iterations` check and the
    argv-or-`--in` refusal, `sysw pack` before its record read, `bundle` before its read).
D7. Replace notice. The non-UTF-8 placeholder below is defensive only. The CLI refuses
    non-UTF-8 arguments before parsing (exit 64). When the output file names an existing regular file (`out_state(path)` is
    `OutState::Regular` before the write, `main.rs:3106`; a symlink to a regular file counts) and `write_private`
    succeeds, `write_out` (`main.rs:3139`) prints one stderr line right after the write, before every line printed
    after that point: `me: replaced <path>`, exit unchanged. <path> is `shell_word(path)` (`main.rs:2024`, the §6h
    quoting `me` already uses for `re-print it with:`): `me: replaced r.bin` (R30, R31), `me: replaced 'a b.bin'`
    (R37), `me: replaced ./-r.bin` (R38); where `shell_word` would print its placeholder (a path not UTF-8, or with a
    control character or a backslash) the line is `me: replaced the <flag> file` with `write_out`'s `flag`
    (`--out` or `--manifest`) (R39: `me: replaced the --out file`). A symlink is named as given (R40: `me: replaced
    l.bin`). Where it falls: `sysw pack` after `sealing:`/`strength:` and before `packed:` (R31); the converter
    before `me: wrote 32 NDEF bytes to …` (R32); `seal` before `me: wrote 512 bytes to …` (R33); `sysw wipe` its
    only line (R34); `bundle` before `me: wrote manifest to …` (R35). No line when the file did not exist (R36),
    when the write fails (R41: exit 32, today's `. It is unchanged.` line, no replace line), or for a standard
    stream name or a device (`OutState::Other`).

### J4 BOM

D8. One leading U+FEFF is removed, by the existing `strip_leading_bom` (`main.rs:5380`, in place on the
    `Zeroizing<String>`), from the text the converter, `bundle` and `seal` read from `--in FILE` or stdin, right
    after the read and before anything else (R50 = O50, R51 = O51, R52 = O52, R53 = O53, R54 = O54, R55 = O55).
    Only one: a second U+FEFF is kept and fails as today (R56, pin). Never: argv records, `--plaintext`, `hash`'s
    argv, `sysw show`'s container bytes. `sysw pack` already does this (R58, pin).
D9. `seal` accepts CRLF. **Coordinator ruling 2026-12-09: §6j J4 (ruled 2026-12-08, "`me` records tolerate CRLF")
    wins over `SPEC_encrypted_payload_delivery` §6.4/§9** (the newer constellation contract); `sysw pack` already
    tolerates it. `seal` removes one `\r` immediately before each `\n` of the text it read (stdin or `--in`), before
    the record CR scan: in the `split('\n')` at `main.rs:2703-2711`, every piece except the last (the one after the
    final `\n`) loses one trailing `\r`. So `printf '%s\r\n' MD1 | me seal --out a.uf2` is `printf '%s\n' MD1 | …`
    (R57 = OC1: exit 0, `me: wrote 512 bytes to a.uf2`). A `\r` anywhere else (inside a record, or on a last line
    with no LF) is refused as today (R59, R59b, R59c, pins, exit 2). The emitted bundle has no CR either way. The
    refusal text `me: record 0 contains '\r', which is the record separator` (R57 at 5b8cc898) was false (LF is the
    separator). Coordinator ruling 2026-12-09 (review fold, WORDING_REVIEW row): the stray-CR refusal reads
    `me: record 0 contains a carriage return (CR); only one CR directly before a line end is removed` (the record
    index as the code computes it; `container.rs`, `EmbeddedSeparator` for `'\r'`), and R59b and R59c assert it. Spec delta §3.3 amends
    `SPEC_encrypted_payload_delivery` lines 836 and 1262; `me-seal-crlf-refused` closes (§8). No joined-lines line is added anywhere: `bundle`, `seal` and `sysw pack` read
    many records by design, and the converter does not join lines (it refuses an interior line break with its own
    text, `non-canonical md1: interior separator '\n' at byte N`, measured), so J4's "(its lines are joined)" would
    be false.

### J3 terminal hint

D10. When a stdin read finds stdin on a terminal, `me` prints one stderr line, then reads:
    `me: reading <what> from stdin — end with Ctrl-D.` + ` (Or give it with --in FILE.)` where `--in` reads the
    same input from a file.

    | read | <what> | `(Or give it with --in FILE.)` | row |
    |---|---|---|---|
    | converter, `ndef` | `the md1, mk1 or mt1 string` | yes | R62, R63, R66 |
    | `bundle` | `the public strings, one per line,` | yes | R60, R61, R67 |
    | `seal` | `the records to seal, one per line,` | yes | R64, R65 |
    | `sysw pack` (records; `-` among argv) | `the records, one per line,` | yes | R68, D17, E4 |
    | `sysw pack --as` | `the wallet descriptor` | yes | R74 |
    | `sysw show -` | `the container` | no | R69, R73 |
    | `sysw show --path-stdin` | `the container file name` | no | R70 |

    So the `bundle` line is `me: reading the public strings, one per line, from stdin — end with Ctrl-D. (Or give
    it with --in FILE.)`. **No read turns echo off: what is typed is shown** (ruling of 2026-12-09, verbatim in the
    scope above). The line never says `(typing is hidden)`, and `tty_echo::ECHO_SHOWN_WARNING` is never printed. The
    `sysw pack` read that me#92 made echo-off is echo-on again (D17: `1`; E4: the line has no `typing is hidden`,
    `0`). A `sysw pack` stream can hold a `pass:` record and one read cannot hide one line, so a `pass:` record typed
    into `sysw pack` at a terminal is shown with the seeds: **provisional coordinator ruling 2026-12-09, an owner
    item** (§8). The `--passphrase-ask` prompt (`rpassword::prompt_password`, `main.rs:3723`) is a passphrase read
    and keeps echo off, exactly as today. `sysw show`'s FILE is a positional, not a flag, so its two lines end after
    `Ctrl-D.` as J3 says for an input with no file flag. The `sysw pack` line replaces me#92's (`… records from
    stdin, one per line — … (Or pass them with --in FILE, or on argv.) …`): J3 rules the `--in` form exactly, and the
    old line does not match J3's test pattern. Not printed: off a terminal (R71, pin), for `--in <tty path>` (a path,
    not stdin), for the `--passphrase-ask` prompt (its own label; out of scope). Order: after D6, immediately before
    the read.
D11. One helper does it: `read_stdin_raw`'s terminal block (`main.rs:5400-5416`) becomes `stdin_hint(what,
    file_flag: bool)` (returns `()`), called by `read_stdin_raw` (which gains the <what> argument so `--as` passes
    `the wallet descriptor`), by the converter, `bundle` and `seal` readers before their `read_to_zeroizing` of
    stdin, and by `read_show_container`'s two stdin reads. The echo-off code is deleted: `mod tty_echo;`
    (`main.rs:13`) and `src/tty_echo.rs`. Their only user is `read_stdin_raw` (`main.rs:5404-5406`;
    `grep -rn 'tty_echo\|EchoOff\|ECHO_SHOWN' crates` finds nothing else), no passphrase read uses them
    (`--passphrase-ask` uses `rpassword`), and keeping them would fail clippy `-D warnings` on dead code.

## 3. Changes

### 3.1 Code (`crates/me-cli/src/main.rs`, lines at 5b8cc898)

- `apply_root_options` (1897): D1/D2 after the merge loop (2002) and before the `seal` requirement (2004), and before
  the `None => return Ok(())` arm for the converter; D3 for `seal`.
- `write_out` (3139): D7 on `Ok`, from the `before` it already computes.
- Converter read (2430-2445), `run_bundle_cli` read (2572-2584), `seal` read (2692-2703): D6 before the read, D10 at
  the read, D8 after it.
- `read_stdin_raw` (5391) and `read_show_container` (631): D10/D11 (hint only; echo-off code and `src/tty_echo.rs`
  deleted). `sysw pack`'s `Records` reader: D6 before `read_stdin_raw`/the `--in` read.
- Root `conflicts_with_all` lists (44, 47, 50): D2's X1/X2 patch. `seal`'s split (2703-2711): D9.
- `seal`'s `Command::Seal` doc and `EXIT_SEAL` (74): §3.2.
- Rewrite the comments at main.rs:2703-2706 and 2715-2717 to say `seal` removes one CR before each LF of stdin/`--in`
  text (§6j J4) and a CR elsewhere in a record is still refused by `encode_section`; update the §6.4 quotes at
  `seal/container.rs:56-57` and the doc comment at `tests/seal_cli.rs:391` to the new SPEC_encrypted_payload_delivery
  text; `refuses_a_record_carrying_a_cr` is unchanged (argv path).

### 3.2 Help text (`--help`; lines at 5b8cc898)

- Lines 40 and 103 (the old text is on exactly these two lines; both are replaced), old `/// Write the NDEF bytes
  to this file (default: --stdout off => requires --out or an encoding flag).` -> new ``/// Write the NDEF bytes to
  this file (default: --stdout off => requires --out or an encoding flag). `-` is no file, as if --out were not
  given. A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.``
  (indentation as each line has it).
- Line 138, old `        /// Write the manifest JSON to this file instead of stdout.` -> new ``        /// Write the
  manifest JSON to this file instead of stdout. A file that is the --in file is refused (exit 8); replacing a file
  prints `me: replaced FILE`.``
- Line 201, old `        /// requirement after that merge, with clap's own text.` -> new ``        /// requirement
  after that merge, with clap's own text. `--out -` is refused (exit 64): the UF2 is never written to stdout.
  A file that is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE`.`` (wrapped at
  the file's width).
- Line 342, old `        /// Write the blob here instead of stdout.` -> new ``        /// Write the blob here instead
  of stdout. `-` is stdout, as if --out were not given. A file that is the --in file is refused (exit 8);
  replacing a file prints `me: replaced FILE`.``
- Line 486-487, old `    Wipe {` + newline + `        #[arg(long, value_name = "FILE")]` -> new `    Wipe {`,
  ``        /// Write the image here (0600) instead of stdout. `-` is stdout, as if --out were not given;
  replacing a file prints `me: replaced FILE`.``, `        #[arg(long, value_name = "FILE")]`.
- Line 75-76 (`EXIT_SEAL`), old `8 refused (a secret on the command line, seed \` + newline + `material without
  --seal-secret); 32` -> new `8 refused (a secret on the command line, seed \` + newline + `material without
  --seal-secret, an --out that is the --in file); 32`. The other legends already say `unsafe output`.

### 3.3 Spec delta (each old text matches once in its file, counted with `grep -c` at 5b8cc898)

`design/SPEC_constellation_cli_uniformity.md` §6j J6:
- old `(today only \`ms hashlock --random\`)` -> new `(today \`ms hashlock --random\`, and \`me seal\`, whose UF2
  never goes to stdout and whose existing text is clap's, so it says \`me: seal needs --out FILE: the UF2 is never
  written to stdout (--out - is stdout and does not count)\`)`

`design/SPEC_systemwide_payloads.md` §5.6:
- old `written into the open stream) it says nothing about the disk. These replace exit 2 for a failed write.` ->
  new: that text, then a new list item:
  `- **The script contract (§6j J3, J4, J6, J8; FIX_stdio_contract, 2026-12-09).** This holds for every \`me\`
  command. \`--out -\` is no \`--out\`: stdout, every stderr line, every gate and the exit code are those of the
  command without \`--out\`; \`seal\`, which never writes to stdout, refuses it (exit 64, \`me: seal needs --out
  FILE: the UF2 is never written to stdout (--out - is stdout and does not count)\`). An \`--out\` or \`--manifest\`
  that is the same file as the \`--in\` file (the same path, a symlink or a hard link) is refused before the input
  is read (exit 8, \`me: the <--out|--manifest> file and the --in file are the same file (the same path, a symlink
  or a hard link), and me does not write into a file it reads its input from. Write to a new name.\`); stdin is
  never that file. Replacing an existing regular file prints \`me: replaced <path>\` right after the write, the
  path as one shell word as printed commands are (\`me: replaced the <--out|--manifest> file\` where that word
  would be the placeholder). One leading U+FEFF is removed from the text the converter, \`bundle\`, \`seal\` and
  \`sysw pack\` read from \`--in\` or stdin. A stdin read at a terminal first prints \`me: reading <what> from
  stdin — end with Ctrl-D.\`, then \` (Or give it with --in FILE.)\` where \`--in\` reads the same input. No read turns echo off:
  what is typed is shown (owner ruling 2026-12-09). \`me seal\` removes one CR before each LF of its input (a CRLF
  file; §6j J4). The <what> table is FIX_stdio_contract D10.`

`design/SPEC_constellation_cli_uniformity.md` §6j J3 (the owner ruling of 2026-12-09 overrides the echo-off clause
for seeds; this PR lands the delta with the GREEN commit, as it lands the J6 delta above). Each old text matches
once (checked by script at 5b8cc898). Old, J3 lines 1525-1531 (from `A secret is`):

```
A secret is
  read with echo off and the line adds `(typing is hidden)`. A secret here is
  any input whose class §6d's argv guard refuses (secret or bearer: an ms1, a
  BIP-39 phrase, entropy hex, an xprv, a passphrase, an mt1 or a signed
  transaction), and every read whose class the tool learns only after
  reading it (every `me sysw pack` and `me seal` record stream).
```

New (the same place):

```
What is typed is shown (ruled 2026-12-09: "A user must be able to see a seed they type anywhere and everywhere.
  Otherwise they will make a mistake."); only a passphrase is read with echo off.
```

Old, J3 tests, lines 1537-1541 (the `me sysw pack` and `me seal` terminal-echo expectations):

```
`(sleep 1; printf
  'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw pack' /dev/null
  2>/dev/null | grep -c zzsecretzz` prints 0 (today 1; the same with `'ms
  decode'` prints 0 today), and so does the same with `'me seal --out
  sealx.bin'` in place of `'me sysw pack'` (today 1);
```

New:

```
`(sleep 1; printf
  'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw pack' /dev/null
  2>/dev/null | grep -c zzsecretzz` prints 1 (today 0; the same with `'ms
  decode'` prints 1, today 0), and so does the same with `'me seal --out
  sealx.bin'` in place of `'me sysw pack'` (today 1);
```

Old, line 1502: `through one echo-off reader (J3), keeps` -> new `through one reader (J3; echo off
only for a passphrase), keeps`.

`design/SPEC_encrypted_payload_delivery.md` (ruling: §6j J4 wins, coordinator 2026-12-09; the emitted bundle still
has no CR, only the INPUT stream of `me seal` tolerates a CRLF line ending). Each old text matches once:
- line 836-837, old `- **No CR.** A \`0x0D\` anywhere is a malformed bundle. CRLF is rejected, not` + newline +
  `  tolerated.` -> new `- **No CR.** A \`0x0D\` anywhere is a malformed bundle. The bundle never carries one. \`me
  seal\` reads its input records as §6j J4 says: one CR before each LF is removed first, so a CRLF file seals; a CR
  anywhere else in a record is refused.`
- line 1262, old `no CR, no empty record,` -> new `no CR in the emitted bundle (a CRLF line ending of the input is
  removed first, §6j J4), no empty record,`

### 3.4 CHANGELOG (`crates/me-cli/CHANGELOG.md`, `## [Unreleased]`, `### Fixed`, a new first item)

"- **The script contract (§6j J3, J4, J6, J8).** `--out -` is stdout, as if `--out` were not given, on the converter,
`sysw pack` and `sysw wipe` (it used to create a file named `-`); `seal` refuses it (exit 64). An `--out` or
`--manifest` that is the `--in` file is refused (exit 8). Replacing an existing file prints `me: replaced <path>`.
One leading UTF-8 BOM is ignored by the converter, `bundle` and `seal`. `--out -` beside `--stdout`, `--hex` or
`--base64` on the converter is that encoding to stdout. `seal` accepts CRLF line endings. A stdin read at a terminal
prints one line saying what it reads and how to end it; what is typed is shown (no read turns echo off; a holder must see the seed they type)."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `me sysw pack/wipe … --out -` | exit 0, file `./-` | stdout, as without `--out` (D1) |
| `me [ndef] … --out -` | exit 0, file `./-`, `me: wrote 32 NDEF bytes to -` | as without `--out`: exit 64 `me: choose an output mode: …` (D1) |
| `me seal … --out -`, `me --out - seal …` | exit 0, file `./-` | exit 64, `me: seal needs --out FILE: the UF2 is never written to stdout (--out - is stdout and does not count)` (D3) |
| `--in F --out F` (`sysw pack`, converter, `seal`), `bundle --in F --manifest F`; also a symlink or hard link | exit 0, F replaced | exit 8, `<D>`, F unchanged (D6) |
| an existing `--out`/`--manifest` file replaced | silent | stderr `me: replaced <path>` (D7) |
| BOM-led input to the converter, `bundle`, `seal` | exit 2 | as without the BOM (D8) |
| stdin read at a terminal | silent wait (`sysw pack`: me#92's line, typing hidden) | the D10 line; what is typed is shown on every read (D10) |
| `me --out - --hex` (`--stdout`, `--base64`; `ndef` too) | exit 64, clap conflict | that encoding to stdout, as without `--out` (D1, D2) |
| `me seal` of a CRLF record file | exit 2, `me: record 0 contains '\r', which is the record separator` | seals, as the LF file does (D9) |
| `--help` of `me`, `ndef`, `bundle`, `seal`, `sysw pack`, `sysw wipe` | §3.2 old | §3.2 new |

No new exit code. New texts: D3, `<D>`, D7, the D10 lines and the §3.2 help sentences.

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory, stdin `/dev/null`, with the base binary (`cargo build
--locked --bins -p mnemonic-engrave` at 5b8cc898, `me 0.15.0`) first on PATH. Runner:
`ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>` (ms's runner with one change: the rows file is read
on fd 3, because on fd 0 two rows after a pty row went missing in one measured run); rows:
`design/FIX_stdio_contract.rows.tsv` (committed here; id TAB command). R0 prints which binary ran. An `O` row is
the oracle: today's output that its R row must equal after the fix (stdout, stderr and exit, byte for byte). A
row marked pin passes today and must still pass. A `D` row is an architect row's measurement (D38 dropped; D17 is the reversed row 17, RED).
`X` rows are the converter `--out -` with an encoding flag (D1, D2); `E4` is D10's no-`typing is hidden` check. RED output is
in the appendix. `MD1` is `md1yqpqqxqq8xtwhw4xwn4qh` (`tests/cli.rs` `MD1_VALID`); `PH` is the BIP-39 all-zero
phrase (`abandon` x11 `about`); `seal` rows filter the generated passphrase line with `grep -v '^    [a-z]'`.

| row | command (exact bytes in the .tsv) | RED (today) | GREEN (after) |
|---|---|---|---|
| R0 | `command -v me; me --version` | the base path, `me 0.15.0` | the GREEN binary's path |
| R1 | `me sysw pack --in s6 --no-passphrase --out - 2>&1 >/dev/null \| grep -c 're-print it with: me sysw show <the file you just wrote>'` (§6j J6 test) | `0`, `a file ./- exists` | `1`, no file |
| R2 | `… \| me sysw pack --no-passphrase --out - \| od -An -c \| head -1` | stdout empty, card `./-`, file | = O2 |
| R3 | `… --region --out - \| wc -c` | `0`, file | = O3 (`65536`) |
| R4 | MD1 `\| me --out -` | exit 0, `me: wrote 32 NDEF bytes to -`, file | = O4 (exit 64, `me: choose an output mode: …`) |
| R5 | MD1 `\| me ndef --out -` | as R4 | = O5 |
| R6 | MD1 `\| me seal --out - 2>&1 \| grep -v …` | exit 0, `me: wrote 512 bytes to -`, file | exit 64, stdout `me: seal needs --out FILE: the UF2 is never written to stdout (--out - is stdout and does not count)`, no file |
| R7 | MD1 `\| me --out - seal …` | as R6 | as R6 |
| R8 | `me sysw wipe --fill zeros --out - \| wc -c` | `0`, file | = O8 (`65536`) |
| R9 | `--out ./-` (pin) | `re-print it with: me sysw show ./-`, file | unchanged |
| R10 | `script … 'me sysw pack --in r.txt --no-passphrase --out -' \| head -1` | `sealing: …`, file | = O10 (`me: stdout is a TERMINAL, and this payload is BEARER.`) |
| R11 | `me bundle --manifest -` (pin, D4) | `me: wrote manifest to -`, file | JSON on stdout, no file |
| X1 | `set -o pipefail; … MD1 \| me --out - --hex \| cat` | exit 64, `error: the argument '--out <FILE>' cannot be used with '--hex'` | = OX1 (exit 0, `031dd1011954006d643179717071717871713878747768773478776e347168fe`) |
| OX1 | the same without `--out -` | exit 0, that hex | unchanged (oracle) |
| X2 | `set -o pipefail; … MD1 \| me ndef --out - --stdout \| od -An -tx1 \| head -1` | exit 64, `… cannot be used with '--stdout'` | = OX2 (exit 0, ` 03 1d d1 01 19 54 00 6d 64 31 79 71 70 71 71 78`) |
| OX2 | the same without `--out -` | exit 0, that line | unchanged (oracle) |
| X4 | `… MD1 \| me --out x --hex; … test -e x` (pin) | exit 64, `error: the argument '--out <FILE>' cannot be used with '--hex'`, `Usage: me --out <FILE>`, no file `x` | unchanged |
| X5 | `… MD1 \| me --hex --out x; … test -e x` (pin) | exit 64, `error: the argument '--hex' cannot be used with '--out <FILE>'`, `Usage: me --hex`, no file `x` | unchanged |
| R20 | `printf '%s\n' "$PH" > s; me sysw pack --in s --out s` (§6j J8 test) | exit 0, sealed card, `s` replaced | exit 8, `<D>` (`--out`), `s unchanged` |
| R21 | `printf 'text:6869\n' > s; me sysw pack --in s --no-passphrase --out s` | exit 0, card | exit 8, stderr `<D>`, `s unchanged` |
| R22 | `ln -s s l; … --in s --out l` | exit 0, `s` replaced | as R21 |
| R23 | `ln s h; … --in s --out h 2>&1 \| tail -1; ls` | `re-print it with: me sysw show h`, `h`, `s` | `<D>`, `h`, `s` (exit 0: `ls`) |
| R24 | `me --in m.txt --out m.txt` | exit 0, m.txt replaced | exit 8, stderr `<D>`, `m.txt unchanged` |
| R25 | `me seal --in t.txt --out t.txt` | exit 0, t.txt replaced | exit 8, stdout `<D>`, `t.txt unchanged` |
| R26 | `me bundle --in m.txt --manifest m.txt` | exit 0, m.txt is the manifest | exit 8, stderr `<D>` (`--manifest`), `m.txt unchanged` |
| R27 | `me sysw pack --in - --no-passphrase --out s < s` | `re-print it with: me sysw show s` | `me: replaced s`, `          re-print it with: me sysw show s` |
| R27b | `printf 'text:6869\n' > ./-; printf 'text:6869\n' \| me sysw pack --in - --no-passphrase --out ./- 2>&1 \| grep -e '^me: replaced' -e 're-print'` (review fold M-1: a file named `-` is the `--out` and `--in -` is stdin, so D6 must not refuse; fails if `--in -` is compared as a path) | not measured at 5b8cc898 (added at the review fold) | `me: replaced ./-`, `          re-print it with: me sysw show ./-` |
| R30 | `printf old > r.bin; … --out r.bin 2>&1 >/dev/null \| grep -c '^me: replaced r.bin$'` (J8 test form) | `0` | `1` |
| R31 | the same, full stderr | 8 card lines | `sealing:` 3 lines, `strength: …`, `me: replaced r.bin`, `packed:   1 record`, the record line, `digest: …`, `re-print it with: me sysw show r.bin` |
| R32 | `printf old > r.ndef; … \| me --out r.ndef` | `me: wrote 32 NDEF bytes to r.ndef` | `me: replaced r.ndef`, then that line |
| R33 | `printf old > r.uf2; … \| me seal --out r.uf2 … \| head -3` | `me: wrote 512 bytes to r.uf2`, blank, `passphrase — …` | `me: replaced r.uf2`, `me: wrote 512 bytes to r.uf2`, blank. Changed 2026-12-25 (me-passphrase-closed-stderr, the passphrase is shown before the write): `head -6`, and `passphrase — …`, blank, blank come first |
| R34 | `printf old > w.bin; me sysw wipe --fill zeros --out w.bin` | stderr empty, `65536` | stderr `me: replaced w.bin`, `65536` |
| R35 | `printf old > m.json; … \| me bundle --manifest m.json 2>&1 \| head -2` | `me: wrote manifest to m.json`, `me: backup needs …` | `me: replaced m.json`, `me: wrote manifest to m.json` |
| R36 | `--out new.bin` (absent) `\| grep -c replaced` (pin) | `0` | `0` |
| R37 | `--out 'a b.bin'` (exists) | `re-print it with: me sysw show 'a b.bin'` | `me: replaced 'a b.bin'`, then that line |
| R38 | `--out=-r.bin` (exists) | `re-print … ./-r.bin` | `me: replaced ./-r.bin`, then that line |
| R39 | `--out "$(printf 'r\tx.bin')"` (exists) | `re-print … <the file you just wrote>` | `me: replaced the --out file`, then that line |
| R40 | `ln -s t.bin l.bin; --out l.bin` | `re-print … l.bin` | `me: replaced l.bin`, then that line |
| R41 | failed write into a 0500 dir over an existing file, `grep -c replaced` (pin) | `0`, `old` | unchanged |
| R50 | BOM + MD1 `\| me bundle` (row 22) | exit 2, `me: cannot classify input: unrecognized HRP …` | = O50 |
| R51 | the same from `--in b.txt` | exit 2, same | = O51 |
| R52 | BOM + MD1 `\| me --hex \| cat` | exit 2, `me: unrecognized HRP …` | = O52 |
| R53 | the same from `--in b.txt` | exit 2, same | = O53 |
| R54 | BOM + MD1 `\| me seal --out a.uf2 …` | exit 2, `me: record 0 … unrecognised record: unrecognized HRP …` | = O54 |
| R55 | the same from `--in b.txt` | exit 2, same | = O55 |
| R56 | two BOMs + MD1 `\| me bundle` (pin) | exit 2, `me: line 1: cannot classify input: unrecognized HRP …` | unchanged |
| R57 | MD1 + CRLF `\| me seal --out a.uf2 2>&1 \| grep -v …` (D9) | exit 2, `me: record 0 contains '\r', which is the record separator` | = OC1 (exit 0, `me: wrote 512 bytes to a.uf2`, the passphrase notice, `load:`/`wipe:` lines) |
| OC1 | the same with LF | exit 0, `me: wrote 512 bytes to a.uf2` … | unchanged (oracle) |
| R58 | BOM + `text:6869` `\| me sysw pack …` (pin) | exit 0 | unchanged |
| R59 | `printf 'MD1\rx\n' \| me seal --out a.uf2 2>&1 \| grep -v …` (a lone CR, pin, D9) | exit 2, `me: record 0 (records count from 0) in the secret section: mnemonic has a non-canonical word separator at byte 24 …` | unchanged |
| R59b | `set -o pipefail; printf '%s\r' MD1 \| me seal --out a.uf2 2>&1 \| grep -v …; echo rc=$?` (pin, review fold I-1, D9: a CR on a last line with no LF is refused; fails if the CR strip also covers the last piece) | not measured at 5b8cc898 (added at the review fold) | `me: record 0 contains a carriage return (CR); only one CR directly before a line end is removed`, `rc=2` |
| R59c | `set -o pipefail; printf '\r%s\n' MD1 \| me seal --out a.uf2 2>&1 \| grep -v …; echo rc=$?` (pin, review fold I-1, D9: a leading CR before the LF is refused; fails if the strip is `trim_matches('\r')`) | not measured at 5b8cc898 (added at the review fold) | the same two lines |
| R60 | `sleep 4 \| timeout 2 script -qfec 'me bundle' /dev/null \| grep -c 'me: reading .* from stdin — end with Ctrl-D'` (§6j J3 test form) | `0` | `1` |
| R61 | `'me bundle'`, `tr -d '\r' \| grep -c -x -F` the D10 `bundle` line (no suffix) | `0` | `1` |
| R62 | `'me --hex'`, `tr -d '\r' \| grep -c -x -F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| R63 | `'me ndef --hex'`, R62's text | `0` | `1` |
| R64 | `'me seal --out sealx.bin'`, `tr -d '\r' \| grep -c -x -F 'me: reading the records to seal, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| R65 | `(sleep 1; printf 'zzsecretzz\n'; sleep 3) \| timeout 3 script -qfec 'me seal --out sealx.bin' /dev/null 2>/dev/null \| grep -c zzsecretzz` (typed seed IS shown; the ruling, pin) | `1` | `1` |
| R66 | the same with `'me --hex'` (pin) | `1` | `1` |
| R67 | the same with `'me bundle'` (pin) | `1` | `1` |
| R68 | `'me sysw pack --no-passphrase --out a.bin'`, `tr -d '\r' \| grep -c -x -F 'me: reading the records, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| R69 | `'me sysw show -'`, `tr -d '\r' \| grep -c -x -F 'me: reading the container from stdin — end with Ctrl-D.'` | `0` | `1` |
| R70 | `'me sysw show --path-stdin'`, `tr -d '\r' \| grep -c -x -F 'me: reading the container file name from stdin — end with Ctrl-D.'` | `0` | `1` |
| R71 | `me bundle < /dev/null 2>&1 \| grep -c 'from stdin'` (pin) | `0` | `0` |
| R73 | the R65 form with `'me sysw show -'` (pin) | `1` | `1` |
| R74 | `'me sysw pack --as md1 --no-passphrase --out a.bin'`, `tr -d '\r' \| grep -c -x -F 'me: reading the wallet descriptor from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| D17 | the R65 form with `'me sysw pack'` (row 17, reversed by the ruling: the typed seed IS shown) | `0` | `1` |
| E4 | `sleep 4 \| timeout 2 script -qfec 'me sysw pack --no-passphrase --out a.bin' /dev/null \| grep -c 'typing is hidden'` | `1` | `0` |
| D38 | `me sysw show /nonexistent 2>&1 \| grep -c /nonexistent; me sysw show /nonexistent` (row 38, dropped) | `0`, exit 32 `me: cannot read the FILE argument: …` | unchanged |

RED rows run: 78 (R0, 55 R rows, 15 O rows, 2 D rows, 4 X rows, E4), all as printed, on the `me 0.15.0` built at
`5b8cc898` (= me origin/master at the fold). Of the 55 R rows, 43 are RED today and 12 are pins whose GREEN equals
RED: R9, R11, R36, R41, R56, R58, R59, R71 and the four typed-seed-is-shown rows R65, R66, R67, R73. Of the other
rows, RED today: X1, X2, D17, E4 (4); pins: X4, X5, D38 (3). So 47 rows are RED and 15 are pins (R0 and the 15 O
rows are neither).

## 6. Tests

New file `crates/me-cli/tests/stdio_contract.rs`, one test per R row, named `stdio_r<N>_<what>` exactly:
`stdio_r1_out_dash_card_names_no_file`, `stdio_r2_out_dash_is_stdout_pack`, `stdio_r3_out_dash_is_stdout_region`,
`stdio_r4_out_dash_is_no_out_converter`, `stdio_r5_out_dash_is_no_out_ndef`, `stdio_r6_seal_out_dash_refused`,
`stdio_r7_seal_root_out_dash_refused`, `stdio_r8_out_dash_is_stdout_wipe`, `stdio_r9_dot_slash_dash_is_a_file`,
`stdio_r10_out_dash_keeps_the_terminal_gate`, `stdio_r11_manifest_dash_is_stdout`,
`stdio_r20_same_file_refused_pack_sealed`, `stdio_r21_same_file_refused_pack`, `stdio_r22_same_file_refused_symlink`,
`stdio_r23_same_file_refused_hard_link`, `stdio_r24_same_file_refused_converter`,
`stdio_r25_same_file_refused_seal`, `stdio_r26_same_file_refused_manifest`, `stdio_r27_stdin_is_never_the_same_file`, `stdio_r27b_stdin_is_never_a_file_named_dash`,
`stdio_r30_replaced_line_spec_row`, `stdio_r31_replaced_line_before_packed`, `stdio_r32_replaced_line_converter`,
`stdio_r33_replaced_line_seal`, `stdio_r34_replaced_line_wipe`, `stdio_r35_replaced_line_manifest`,
`stdio_r36_no_replaced_line_for_a_new_file`, `stdio_r37_replaced_path_single_quoted`,
`stdio_r38_replaced_leading_dash_gets_dot_slash`, `stdio_r39_replaced_unprintable_path_named_by_flag`,
`stdio_r40_replaced_symlink_named_as_given`, `stdio_r41_no_replaced_line_on_a_failed_write`,
`stdio_r50_bom_bundle_stdin`, `stdio_r51_bom_bundle_in_file`, `stdio_r52_bom_converter_stdin`,
`stdio_r53_bom_converter_in_file`, `stdio_r54_bom_seal_stdin`, `stdio_r55_bom_seal_in_file`,
`stdio_r56_second_bom_kept`, `stdio_r57_seal_crlf_accepted`, `stdio_r58_bom_pack_unchanged`, `stdio_r59_seal_lone_cr_still_refused`, `stdio_r59b_seal_cr_without_lf_still_refused` (runs R59b and R59c),
`stdio_r60_tty_hint_spec_row`, `stdio_r61_tty_hint_bundle`, `stdio_r62_tty_hint_converter`, `stdio_r63_tty_hint_ndef`,
`stdio_r64_tty_hint_seal`, `stdio_r65_seal_typed_record_is_echoed`, `stdio_r66_converter_typed_string_is_echoed`,
`stdio_r67_bundle_typed_string_is_echoed`, `stdio_r68_tty_hint_pack`, `stdio_r69_tty_hint_show_dash`,
`stdio_r70_tty_hint_path_stdin`, `stdio_r71_no_hint_off_a_terminal`, `stdio_r73_show_dash_typed_is_echoed`,
`stdio_r74_tty_hint_pack_as`, `stdio_x1_out_dash_with_hex_is_hex`, `stdio_x2_out_dash_with_stdout_is_stdout`,
`stdio_x4_out_then_hex_still_conflicts`, `stdio_x5_hex_then_out_still_conflicts`,
`stdio_d17_pack_typed_record_is_echoed`, `stdio_e4_pack_line_never_says_typing_is_hidden`.
Each R test with an O row runs the O form in the same test and asserts equal stdout, stderr and exit. The tty rows
(R60-R70, R73, R74, D17, E4) follow `tests/sysw_pack_tty_echo.rs`'s `typed_under_pty` pattern (script(1) on a pty, then
`stty -a` to see echo stays on where the row types), are `#[cfg(unix)]`, and assert on what the terminal displayed;
R71 runs with stdin `/dev/null`. Unit tests in `main.rs`: `replaced_line_uses_shell_word` (`r.bin`, `-r.bin` ->
`./-r.bin`, `a b.bin` -> `'a b.bin'`, a tab -> `the --out file`) and `out_dash_maps_to_none_before_seal_check`.

Tests that change (found by grep of `crates/me-cli/tests` and `src` for the old texts, for `--out` on an existing
file, and for `--in F` with `--out F`):
- `tests/sysw_pack_tty_echo.rs` is inverted (ruling of 2026-12-09): `me_sysw_pack_tty_typed_record_is_not_echoed`
  (lines 50-64) becomes `me_sysw_pack_tty_typed_record_is_echoed` and asserts `out.contains(TYPED)`, and its
  `(typing is hidden)` assertion (line 61) is replaced by `!out.contains("typing is hidden")`; its header comment
  and the doc comment on the test (lines 1-4, 47-49) are rewritten to say a typed seed is shown.
  `me_sysw_pack_tty_echo_is_restored_after_the_read` stays (echo is on before and after). No test pins me#92's
  whole line (`grep -rn 'reading records from stdin' crates/me-cli/tests` is empty).
- `src/tty_echo.rs` (with any unit tests in it) is deleted with `mod tty_echo;` (D11).
- `tests/seal_cli.rs:391`: doc comment only (the §6.4 quote, §3.1); `refuses_a_record_carrying_a_cr` is unchanged (argv path).
- No test runs `--out -` or `--in F --out F` (`grep -rn '"--out", "-"' crates/me-cli/tests` is empty).
- The overwrite tests (`world_readable_output.rs:62`, `cli.rs:1056` `manifest_overwrite_shrink_no_trailing_bytes`,
  `bh1119_me_output_integrity.rs:352`) assert file contents, modes and the failed-write line, not the absence of
  a stderr line, and stay. `in_dash_stdin.rs:96` asserts `contains("me: wrote 512 bytes to s.bin")` and stays.
- `exit_digits.rs:226-280` checks legend substrings (`8 refused`), which the `EXIT_SEAL` change keeps.
The builder runs the full suite on GREEN and lists in its report any other test whose pinned stderr gains a D7 or
D10 line, with the diff of its expectation; none is known.

## 7. Manual lockstep

For a separate mnemonic-toolkit PR, `docs/manual/src/40-cli-reference/48-me.md` (lines at tk `3484cc22`; each old
matches once):
- line 44, old "`--out` files are created owner-only (`0600`)." -> new "`--out` files are created owner-only
  (`0600`). `--out -` is stdout, exactly as leaving out `--out` (`me seal`, whose UF2 never goes to stdout, refuses
  it, exit 64; `bundle --manifest -` writes to stdout). An `--out` or `--manifest` that is the same file as the
  `--in` file (the same path, a symlink or a hard link) is refused before anything is read (exit 8); stdin (`--in
  -`) never counts. Replacing an existing file prints `me: replaced <path>` on stderr."
- line 45, after the row `| Streams | … goes to stderr |`, a new row: "| Stdin | At a terminal, a read from stdin
  first prints one line on stderr naming what it reads, for example `me: reading the md1, mk1 or mt1 string from
  stdin — end with Ctrl-D. (Or give it with --in FILE.)`; what is typed is shown (no read turns echo off). One
  leading UTF-8 byte-order mark is ignored in a string or record read from `--in` or stdin, and `me seal` reads a
  CRLF line ending as an LF |"
- line 72, old "| `--out <FILE>` | Write the NDEF bytes to this file (default: --stdout off => requires --out or an
  encoding flag) |" -> new "| `--out <FILE>` | Write the NDEF bytes to this file (default: --stdout off => requires
  --out or an encoding flag). `-` is no file, as if --out were not given. A file that is the --in file is refused
  (exit 8); replacing a file prints `me: replaced FILE` |"
- line 120, old "| `--manifest <FILE>` | Write the manifest JSON to this file instead of stdout |" -> new "| `--manifest
  <FILE>` | Write the manifest JSON to this file instead of stdout. A file that is the --in file is refused (exit
  8); replacing a file prints `me: replaced FILE` |"
- line 193, old "| `--out <FILE>` | Write the blob here instead of stdout |" -> new "| `--out <FILE>` | Write the blob here
  instead of stdout. `-` is stdout, as if --out were not given. A file that is the --in file is refused (exit 8);
  replacing a file prints `me: replaced FILE` |"
- line 278, old "| `--out <FILE>` | Write the image here (`0600`) instead of stdout. `me sysw wipe --help` gives this flag
  no description |" -> new "| `--out <FILE>` | Write the image here (0600) instead of stdout. `-` is stdout, as if
  --out were not given; replacing a file prints `me: replaced FILE` |"
- line 365, old "| `--out <OUT>` | Write the UF2 here. Created 0600. REQUIRED — never stdout, because the passphrase shares
  that stream |" -> new "| `--out <OUT>` | Write the UF2 here. Created 0600. REQUIRED — never stdout, because the
  passphrase shares that stream. `--out -` is refused (exit 64): the UF2 is never written to stdout. A file that
  is the --in file is refused (exit 8); replacing a file prints `me: replaced FILE` |"
- line 439 (exit `8`), old "seed material to `seal` without `--seal-secret`," -> new "seed material to `seal`
  without `--seal-secret`, an `--out` or `--manifest` that is the `--in` file,"
- line 441 (exit `64`), old "(an unknown flag, no output mode," -> new "(an unknown flag, no output mode, `seal
  --out -`,"

## 8. Records

WORDING_REVIEW (to log, all me): W1 D3 `me: seal needs --out FILE: the UF2 is never written to stdout (--out - is
stdout and does not count)` (J6's widened form, for a verb whose existing text is clap's); W2 `<D>`, the same-file
text (ms's D6 text with `me`, and `--manifest` for `bundle`); W3 D7 `me: replaced <path>` and its placeholder `me:
replaced the <flag> file`; W4 the D10 <what> words (`the md1, mk1 or mt1 string`, `the public strings, one per
line,`, `the records to seal, one per line,`, `the records, one per line,`, `the wallet descriptor`, `the
container`, `the container file name`) and the decision that `sysw show`'s two lines end after `Ctrl-D.` (FILE is
a positional); W5 the `sysw pack` line replacing me#92's wording (J3's ruled `(Or give it with --in FILE.)` drops
me#92's `or on argv`); W6 the §3.2 help sentences and the `EXIT_SEAL` clause; W7 the §7 manual texts; W8 D1's
reading that `me --out -` is "choose an output mode" (exit 64), not `--stdout`.

FOLLOWUPS lines (listed for direct push to me `design/FOLLOWUPS.md` after merge; none in this PR):
- `- [me-sysw-pack-out-same-file-as-input] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mnemonic-engrave :: --in F --out F (and bundle --in F --manifest F) refused with exit 8 on sysw pack, the converter, seal and bundle (§6j J8) (2026-12-09: fixed).`
- `- [me-bundle-bom-refused] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: one leading UTF-8 BOM is removed from the converter, bundle and seal inputs (§6j J4) (2026-12-09: fixed).`
- `- [me-out-dash-is-file] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mnemonic-engrave :: me --out - is no --out on the converter, sysw pack and sysw wipe, and refused by seal (§6j J6); the constellation item stays open for md, mk, mt.`
- `- [me-out-replace-notice] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mnemonic-engrave :: me prints me: replaced <path> for --out and --manifest (§6j J8); the constellation item stays open for the other tools.`
- `- [me-silent-tty-wait] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mnemonic-engrave :: every me stdin read at a terminal prints the §6j J3 line; the constellation item stays open for mk, md, mt.`
- `- [arch6j-r2-s1-me-seal-echo] status=wontfix@brian-2026-12-09 grade=I kind=secret owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md refs=rvin-dash-me-m7-seal-in-dash-echo repo=mnemonic-engrave :: me seal reads stdin at a terminal with echo on (§6j J3 test row; R65): withdrawn by the owner ruling that a typed seed is always visible (2026-12-09: wontfix).`
- `- [me-converter-bundle-tty-echo] status=wontfix@brian-2026-12-09 grade=M kind=secret owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: the converter and bundle show a typed string at a terminal before classifying it (R66, R67: 1 at 5b8cc898): withdrawn by the owner ruling that a typed seed is always visible (2026-12-09: wontfix).`
- `- [me-sysw-show-dash-tty-echo] status=wontfix@brian-2026-12-09 grade=N kind=secret owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: me sysw show - echoes typed bytes at a terminal (R73: 1 at 5b8cc898): withdrawn by the owner ruling that a typed seed is always visible (2026-12-09: wontfix).`
- `- [me-sysw-pack-tty-echo] status=wontfix@brian-2026-12-09 grade=I kind=secret owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md refs=arch6j-r2-s1-me-seal-echo repo=mnemonic-engrave :: me sysw pack read stdin records at a terminal with echo off after me#92 (D17: 0 at 5b8cc898), the reverse of the owner ruling that a typed seed is always visible; me#92's echo-off is reversed here (2026-12-09: wontfix).`
- `- [me-bundle-manifest-dash-is-file] status=open grade=N kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: bundle --manifest - writes a 0600 file named - (R11); §6j J6 names only --out, and the manifest's default is already stdout, so a ruling on whether --manifest - means stdout is owed.`
- `- [me-seal-crlf-refused] status=closed@<GREEN sha> grade=N kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: seal refused a CRLF record stream (me: record 0 contains '\r', R57) while §6j J4 says me records tolerate CRLF; ruled 2026-12-09 that J4 wins, seal removes one CR before each LF, SPEC_encrypted_payload_delivery amended (2026-12-09: fixed).`
- `- [ms-run-rows-fd0] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: ms design/FIX_stdio_contract.run-rows.sh reads its rows on fd 0; in one me run with pty rows two rows went missing; the me copy reads on fd 3 and gives every row stdin /dev/null.` (for ms `design/FOLLOWUPS.md`)

Review `agent-reports/review-fixdoc-me-stdio-1209.md` Minors M-1..M-5 and Nits N-1..N-3 are NOT folded; its
proposed FOLLOWUPS lines (verbatim; direct-pushed after the merge, none in this PR):
- [me-out-dash-root-before-verb] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#m-1 repo=mnemonic-engrave :: root-position --out - is refused before a verb with no --out (me --out - bundle) or with its own --out, where §6j J6 makes it no --out.
- [me-replace-notice-inside-pack-card] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#m-2 repo=mnemonic-engrave :: me: replaced prints after sealing:/strength: in the sysw pack card, while §6j J8 says before the verb's success lines; log as a narrowing or move.
- [me-manual-out-dash-is-stdout-converter] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#m-3 repo=mnemonic-toolkit :: 48-me.md line 44 new text says --out - is stdout, but the converter with --out - alone exits 64 choose an output mode.
- [me-bundle-manifest-dash-is-file-regrade] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#m-4 refs=me-bundle-manifest-dash-is-file repo=mnemonic-engrave :: bundle --manifest - | jq gets empty stdout at exit 0 and a file named -; regrade N to M, an owner ruling is owed.
- [me-preview-plate-same-file-as-in] status=open grade=M kind=input owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#m-5 repo=mnemonic-engrave :: bundle --preview DIR plates are not checked against --in for the same file (§6j J8); an --in named as a planned plate inside DIR is overwritten (unmeasured).
- [me-fixdoc-help-backtick-escape] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#n-1 repo=mnemonic-engrave :: FIX_stdio_contract §3.2 writes help text with \` escapes inside code spans; a literal copy puts backslashes in --help.
- [me-shell-word-non-utf8-unreachable] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#n-2 repo=mnemonic-engrave :: D7's non-UTF-8 placeholder case is unreachable: me refuses a non-UTF-8 argv at 64 before parsing.
- [me-seal-out-two-texts] status=open grade=N kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-me-stdio-1209.md#n-3 repo=mnemonic-engrave :: seal without --out keeps clap's text while seal --out - gets the D3 text; J6 widens one existing text, so both could print D3's.

Owner ruling 2026-12-09 (Brian, verbatim): "A user must be able to see a seed they type anywhere and everywhere. Otherwise they will make a mistake." The coordinator's
`status/secret-criticals.md` rows `arch6j-r2-s1-me-seal-echo` (I), `rvin-dash-me-m7-seal-in-dash-echo` (M) and
`me-sysw-pack-tty-echo` (I, `main.rs:4265@10f5f938`, "open: fixed in draft me#92") are withdrawn,
`wontfix@brian-2026-12-09`; `me-converter-bundle-tty-echo` (M) and `me-sysw-show-dash-tty-echo` (N) are filed as
wontfix by the lines above (a coordinator row each, marked wontfix). Nothing here turns echo off, so nothing here
closes on the GREEN commit but the J4/J6/J8/J3-hint lines.

**Owner items** (decisions logged, not made by this doc):
- `pass:` record typed into `me sysw pack` at a terminal is SHOWN with the seeds (coordinator ruling 2026-12-09,
  provisional): one read cannot hide one line, and the ruling exempts passphrase prompts only. Brian has not
  ruled on this point. If he rules the other way, the `sysw pack` read would need a per-line hide, a new design.
- J4 CRLF: settled by the coordinator (J4 wins; D9). Nothing open.

SECRET lines:
SECRET none (the three SECRET lines of the earlier draft, `me seal`, the converter/`bundle` and `sysw show -`
echo-on reads, are withdrawn by the ruling above; nothing in this fix turns echo on or off for a secret that the
ruling does not name).
No other path here moves key material: D1 sends to stdout exactly what omitting `--out` sends, with its gates; D3
and D6 refuse before reading; D7 prints a path the holder typed; D8 removes one fixed character.

## 9. Gate

The repo's full gate on the GREEN head: coordinator `scripts/build-gate.sh` for `[mnemonic-engrave]` (`cargo fmt
--check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo nextest run --locked --no-fail-fast` with the
seedhammer submodule and Go on PATH; the `minisign-pin`, `docs-only-test` and `shared-ci` extras), or a
`gate-receipt.sh check` exit 0 on that head; plus the 78 rows re-run on
the GREEN binary with `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`, each R row matching its GREEN column (an R row with
an O row equal to it byte for byte), pins and D rows unchanged.

## Appendix: RED run at 5b8cc898 (verbatim runner output; each stream capped at 12 lines; regenerated at the fold of review-fixdoc-me-stdio-1209)

### R0
$ command -v me; me --version
exit=0
--- stdout
/scratch/cache/fix-stdio-me-1209/binbase/me
me 0.15.0
--- stderr
### R1
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > s6; me sysw pack --in s6 --no-passphrase --out - 2>&1 >/dev/null | grep -c 're-print it with: me sysw show <the file you just wrote>'; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
0
a file ./- exists
--- stderr
### R2
$ printf 'text:6869\n' | me sysw pack --no-passphrase --out - | od -An -c | head -1; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
a file ./- exists
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show ./-
### O2
$ printf 'text:6869\n' | me sysw pack --no-passphrase | od -An -c | head -1; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
   M   N   E   M   S   Y   S   W 001  \0  \0  \0  \0  \0  \0  \0
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show <the file you just wrote>
### R3
$ printf 'text:6869\n' | me sysw pack --no-passphrase --region --out - | wc -c; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
0
a file ./- exists
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
me: region image — 61 bytes of container, padded with 0xFF to 65536; write it at 0x10D00000
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show ./-
### O3
$ printf 'text:6869\n' | me sysw pack --no-passphrase --region | wc -c; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
65536
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
me: region image — 61 bytes of container, padded with 0xFF to 65536; write it at 0x10D00000
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show <the file you just wrote>
### R4
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
me: wrote 32 NDEF bytes to -
### O4
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=64
--- stdout
--- stderr
me: choose an output mode: --out <file>, --stdout, --hex, or --base64
      (a wallet export or descriptor is packed with `me sysw pack --as <descriptor|md1>`, not converted here)
### R5
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
me: wrote 32 NDEF bytes to -
### O5
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=64
--- stdout
--- stderr
me: choose an output mode: --out <file>, --stdout, --hex, or --base64
      (a wallet export or descriptor is packed with `me sysw pack --as <descriptor|md1>`, not converted here)
### R6
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out - 2>&1 | grep -v '^    [a-z]'; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
me: wrote 512 bytes to -

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify ./-   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
a file ./- exists
--- stderr
### R7
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --out - seal 2>&1 | grep -v '^    [a-z]'; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
me: wrote 512 bytes to -

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify ./-   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
a file ./- exists
--- stderr
### R8
$ me sysw wipe --fill zeros --out - | wc -c; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
0
a file ./- exists
--- stderr
### O8
$ me sysw wipe --fill zeros | wc -c; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
65536
--- stderr
### R9
$ printf 'text:6869\n' | me sysw pack --no-passphrase --out ./- 2>&1 | tail -1; test -f ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
          re-print it with: me sysw show ./-
a file ./- exists
--- stderr
### R10
$ printf 'text:6869\n' > r.txt; timeout 5 script -qfec 'me sysw pack --in r.txt --no-passphrase --out -' /dev/null | tr -d '\r' | head -1; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
sealing:  NOT SEALED — no record in this payload is secret material, so there 
a file ./- exists
--- stderr
### O10
$ printf 'text:6869\n' > r.txt; timeout 5 script -qfec 'me sysw pack --in r.txt --no-passphrase' /dev/null | tr -d '\r' | head -1; test -e ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
me: stdout is a TERMINAL, and this payload is BEARER.
--- stderr
### R11
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle --manifest - 2>&1 | head -1; test -f ./- && echo 'a file ./- exists'; true
exit=0
--- stdout
me: wrote manifest to -
a file ./- exists
--- stderr
### X1
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --out - --hex | cat
exit=64
--- stdout
--- stderr
error: the argument '--out <FILE>' cannot be used with '--hex'

Usage: me --out <FILE>

For more information, try '--help'.
### OX1
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### X2
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef --out - --stdout | od -An -tx1 | head -1
exit=64
--- stdout
--- stderr
error: the argument '--out <FILE>' cannot be used with '--stdout'

Usage: me --out <FILE>

For more information, try '--help'.
### OX2
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef --stdout | od -An -tx1 | head -1
exit=0
--- stdout
 03 1d d1 01 19 54 00 6d 64 31 79 71 70 71 71 78
--- stderr
### X4
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --out x --hex; rc=$?; test -e x && echo 'a file x exists'; exit $rc
exit=64
--- stdout
--- stderr
error: the argument '--out <FILE>' cannot be used with '--hex'

Usage: me --out <FILE>

For more information, try '--help'.
### X5
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --hex --out x; rc=$?; test -e x && echo 'a file x exists'; exit $rc
exit=64
--- stdout
--- stderr
error: the argument '--hex' cannot be used with '--out <FILE>'

Usage: me --hex

For more information, try '--help'.
### R20
$ set -o pipefail; PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > s; cp s s.orig; me sysw pack --in s --out s 2>&1 | grep -v '^    [a-z]'; rc=$?; cmp -s s s.orig && echo 's unchanged'; exit $rc
exit=0
--- stdout
sealing:  SEALED — this payload holds secret material (record 0 (BIP-39 mnemonic)), so it is encrypted 
      and opens only with the passphrase below. Pass --no-passphrase to write it in 
      cleartext instead.
passphrase — write this down and store it APART from the machine:


strength: 12 words — at or above the threshold
packed:   1 record
          record 0: BIP-39 seed phrase, 12 words — sealed
digest:   none — this payload has no public section
          re-print it with: me sysw show s
--- stderr
### R21
$ printf 'text:6869\n' > s; cp s s.orig; me sysw pack --in s --no-passphrase --out s; rc=$?; cmp -s s s.orig && echo 's unchanged'; exit $rc
exit=0
--- stdout
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show s
### R22
$ printf 'text:6869\n' > s; cp s s.orig; ln -s s l; me sysw pack --in s --no-passphrase --out l; rc=$?; cmp -s s s.orig && echo 's unchanged'; exit $rc
exit=0
--- stdout
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show l
### R23
$ printf 'text:6869\n' > s; ln s h; me sysw pack --in s --no-passphrase --out h 2>&1 | tail -1; ls
exit=0
--- stdout
          re-print it with: me sysw show h
h
s
--- stderr
### R24
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; cp m.txt m.orig; me --in m.txt --out m.txt; rc=$?; cmp -s m.txt m.orig && echo 'm.txt unchanged'; exit $rc
exit=0
--- stdout
--- stderr
me: wrote 32 NDEF bytes to m.txt
### R25
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > t.txt; cp t.txt t.orig; me seal --in t.txt --out t.txt 2>&1 | grep -v '^    [a-z]'; rc=$?; cmp -s t.txt t.orig && echo 't.txt unchanged'; exit $rc
exit=0
--- stdout
me: wrote 512 bytes to t.txt

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify t.txt   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
--- stderr
### R26
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > m.txt; cp m.txt m.orig; me bundle --in m.txt --manifest m.txt >/dev/null; rc=$?; cmp -s m.txt m.orig && echo 'm.txt unchanged'; exit $rc
exit=0
--- stdout
--- stderr
me: wrote manifest to m.txt
me: backup needs 1 public plate, plus one ms1 plate per seed you hold:
me: NOTE — this md1 is a TEMPLATE: it carries the policy and NONE of the cosigner keys. The plate above cannot restore this wallet alone. You also need every cosigner's xpub — an mk1 card each, not counted here — or every seed.
  plate 1/1  md1 policy  → push via NFC & engrave
  (per seed)  ms1 secret  → TYPE ON DEVICE (New > Input Seed > CODEX32); never via this tool
### R27
$ printf 'text:6869\n' > s; me sysw pack --in - --no-passphrase --out s < s 2>&1 | grep -e '^me: replaced' -e 're-print'
exit=0
--- stdout
          re-print it with: me sysw show s
--- stderr
### R30
$ printf old > r.bin; printf 'text:6869\n' | me sysw pack --no-passphrase --out r.bin 2>&1 >/dev/null | grep -c '^me: replaced r.bin$'
exit=1
--- stdout
0
--- stderr
### R31
$ printf old > r.bin; printf 'text:6869\n' | me sysw pack --no-passphrase --out r.bin
exit=0
--- stdout
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show r.bin
### R32
$ printf old > r.ndef; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --out r.ndef
exit=0
--- stdout
--- stderr
me: wrote 32 NDEF bytes to r.ndef
### R33
$ printf old > r.uf2; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out r.uf2 2>&1 | grep -v '^    [a-z]' | head -3
exit=0
--- stdout
me: wrote 512 bytes to r.uf2

passphrase — write this down and store it APART from the machine:
--- stderr
### R34
$ printf old > w.bin; me sysw wipe --fill zeros --out w.bin; wc -c < w.bin
exit=0
--- stdout
65536
--- stderr
### R35
$ printf old > m.json; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle --manifest m.json 2>&1 | head -2
exit=0
--- stdout
me: wrote manifest to m.json
me: backup needs 1 public plate, plus one ms1 plate per seed you hold:
--- stderr
### R36
$ printf 'text:6869\n' | me sysw pack --no-passphrase --out new.bin 2>&1 | grep -c replaced
exit=1
--- stdout
0
--- stderr
### R37
$ printf old > 'a b.bin'; printf 'text:6869\n' | me sysw pack --no-passphrase --out 'a b.bin' 2>&1 | grep -e '^me: replaced' -e 're-print'
exit=0
--- stdout
          re-print it with: me sysw show 'a b.bin'
--- stderr
### R38
$ printf old > ./-r.bin; printf 'text:6869\n' | me sysw pack --no-passphrase --out=-r.bin 2>&1 | grep -e '^me: replaced' -e 're-print'
exit=0
--- stdout
          re-print it with: me sysw show ./-r.bin
--- stderr
### R39
$ f="$(printf 'r\tx.bin')"; printf old > "$f"; printf 'text:6869\n' | me sysw pack --no-passphrase --out "$f" 2>&1 | grep -e '^me: replaced' -e 're-print'
exit=0
--- stdout
          re-print it with: me sysw show <the file you just wrote>
--- stderr
### R40
$ printf old > t.bin; ln -s t.bin l.bin; printf 'text:6869\n' | me sysw pack --no-passphrase --out l.bin 2>&1 | grep -e '^me: replaced' -e 're-print'
exit=0
--- stdout
          re-print it with: me sysw show l.bin
--- stderr
### R41
$ printf 'text:6869\n' > r.txt; mkdir d; printf old > d/x; chmod 500 d; me sysw pack --in r.txt --no-passphrase --out d/x 2>&1 | grep -c -e replaced; chmod 700 d; cat d/x; echo
exit=0
--- stdout
0
old
--- stderr
### R50
$ printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle
exit=2
--- stdout
--- stderr
me: cannot classify input: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
### O50
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle
exit=0
--- stdout
{
  "tool": "me",
  "version": "0.15.0",
  "wallet_plates": 2,
  "key_slots": 1,
  "keyless_template": true,
  "missing_keys": [
    {
      "md1_plates": [
        1
      ],
      "key_slots": 1,
--- stderr
me: backup needs 1 public plate, plus one ms1 plate per seed you hold:
me: NOTE — this md1 is a TEMPLATE: it carries the policy and NONE of the cosigner keys. The plate above cannot restore this wallet alone. You also need every cosigner's xpub — an mk1 card each, not counted here — or every seed.
  plate 1/1  md1 policy  → push via NFC & engrave
  (per seed)  ms1 secret  → TYPE ON DEVICE (New > Input Seed > CODEX32); never via this tool
### R51
$ printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me bundle --in b.txt
exit=2
--- stdout
--- stderr
me: cannot classify input: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
### O51
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me bundle --in b.txt
exit=0
--- stdout
{
  "tool": "me",
  "version": "0.15.0",
  "wallet_plates": 2,
  "key_slots": 1,
  "keyless_template": true,
  "missing_keys": [
    {
      "md1_plates": [
        1
      ],
      "key_slots": 1,
--- stderr
me: backup needs 1 public plate, plus one ms1 plate per seed you hold:
me: NOTE — this md1 is a TEMPLATE: it carries the policy and NONE of the cosigner keys. The plate above cannot restore this wallet alone. You also need every cosigner's xpub — an mk1 card each, not counted here — or every seed.
  plate 1/1  md1 policy  → push via NFC & engrave
  (per seed)  ms1 secret  → TYPE ON DEVICE (New > Input Seed > CODEX32); never via this tool
### R52
$ set -o pipefail; printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --hex | cat
exit=2
--- stdout
--- stderr
me: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
### O52
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### R53
$ set -o pipefail; printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me --in b.txt --hex | cat
exit=2
--- stdout
--- stderr
me: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
### O53
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me --in b.txt --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### R54
$ set -o pipefail; printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=2
--- stdout
me: record 0 (records count from 0) in the secret section: unrecognised record: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
--- stderr
### O54
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=0
--- stdout
me: wrote 512 bytes to a.uf2

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify a.uf2   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
--- stderr
### R55
$ set -o pipefail; printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me seal --in b.txt --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=2
--- stdout
me: record 0 (records count from 0) in the secret section: unrecognised record: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
--- stderr
### O55
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; me seal --in b.txt --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=0
--- stdout
me: wrote 512 bytes to a.uf2

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify a.uf2   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
--- stderr
### R56
$ printf '\xef\xbb\xbf\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle
exit=2
--- stdout
--- stderr
me: cannot classify input: unrecognized HRP (expected md, mk, ms, or mt; the text before the first '1' is not shown, because it may be secret)
### R57
$ set -o pipefail; printf '%s\r\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=2
--- stdout
me: record 0 contains '\r', which is the record separator
--- stderr
### OC1
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=0
--- stdout
me: wrote 512 bytes to a.uf2

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify a.uf2   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
--- stderr
### R58
$ printf '\xef\xbb\xbftext:6869\n' | me sysw pack --no-passphrase --out a.bin 2>&1 | tail -1
exit=0
--- stdout
          re-print it with: me sysw show a.bin
--- stderr
### R59
$ set -o pipefail; printf 'md1yqpqqxqq8xtwhw4xwn4qh\rx\n' | me seal --out a.uf2 2>&1 | grep -v '^    [a-z]'
exit=2
--- stdout
me: record 0 (records count from 0) in the secret section: mnemonic has a non-canonical word separator at byte 24 — words must be separated by exactly one ASCII space, with none leading or trailing. The device splits on a single space and would refuse this backup AFTER the ~31 s key derivation, reporting it as unreadable (§6.4). Re-run with the words single-spaced.
--- stderr
### R60
$ sleep 4 | timeout 2 script -qfec 'me bundle' /dev/null | grep -c 'me: reading .* from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R61
$ sleep 4 | timeout 2 script -qfec 'me bundle' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the public strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R62
$ sleep 4 | timeout 2 script -qfec 'me --hex' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R63
$ sleep 4 | timeout 2 script -qfec 'me ndef --hex' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R64
$ sleep 4 | timeout 2 script -qfec 'me seal --out sealx.bin' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the records to seal, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R65
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me seal --out sealx.bin' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=0
--- stdout
1
--- stderr
### R66
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me --hex' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=0
--- stdout
1
--- stderr
### R67
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me bundle' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=0
--- stdout
1
--- stderr
### R68
$ sleep 4 | timeout 2 script -qfec 'me sysw pack --no-passphrase --out a.bin' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the records, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R69
$ sleep 4 | timeout 2 script -qfec 'me sysw show -' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the container from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R70
$ sleep 4 | timeout 2 script -qfec 'me sysw show --path-stdin' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the container file name from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R71
$ me bundle < /dev/null 2>&1 | grep -c 'from stdin'
exit=1
--- stdout
0
--- stderr
### R73
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw show -' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=0
--- stdout
1
--- stderr
### R74
$ sleep 4 | timeout 2 script -qfec 'me sysw pack --as md1 --no-passphrase --out a.bin' /dev/null | tr -d '\r' | grep -c -x -F 'me: reading the wallet descriptor from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### D17
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw pack' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=1
--- stdout
0
--- stderr
### E4
$ sleep 4 | timeout 2 script -qfec 'me sysw pack --no-passphrase --out a.bin' /dev/null | grep -c 'typing is hidden'
exit=0
--- stdout
1
--- stderr

Session terminated, killing shell... ...killed.
### D38
$ me sysw show /nonexistent 2>&1 | grep -c /nonexistent; me sysw show /nonexistent
exit=32
--- stdout
0
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
