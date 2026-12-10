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
row 17 (J3 `sysw pack` echo-off, me#92 `45500058`) and row 38 (J9 `me sysw show` path, me#91). **Out of scope:**
row 44 (J12, the `--passphrase-ask` remedy) and anything that needs `--passphrase-exact`; they move to the
passphrase-convention `me` unit (ruling 1 of 2026-12-09). This fix never touches the payload passphrase.

The same rules reach further on `me` than the architect's rows, and the rows here cover it (each extension is a
D-row below and is logged in §8): J6 holds for every `--out` (the converter and `ndef`, `seal`, `sysw pack`, `sysw
wipe`), J8 for every output file that can be an input (`--out` and `bundle --manifest`), J4's BOM for every text
reader that refuses one today (the converter, `bundle`, `seal`), and J3 for every stdin read (the converter,
`bundle`, `seal`, `sysw pack`, `sysw show -`, `sysw show --path-stdin`). J3's echo-off for `seal` is §6j's own
J3 test row (`'me seal --out sealx.bin'`, today 1) and closes the registered secret `arch6j-r2-s1-me-seal-echo`.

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
  R73: the marker reaches the terminal, 1). `sysw pack` prints `me: reading records from stdin, one per line — end
  with Ctrl-D. (Or pass them with --in FILE, or on argv.) (typing is hidden)` (me#92), which does not match J3's
  form `reading <what> from stdin — end with Ctrl-D` nor its ruled `(Or give it with --in FILE.)` (R68), and the
  same line under `--as` names records, not the descriptor it reads (R74).

**Re-measure (ruling 2: rows 16, 17, 22, 31, 34, 35, 38 on `me 0.15.0` built at 5b8cc898).**
- row 16: RED (R60-R64; `me bundle` and `me --hex` at a terminal wait silently, `timeout` rc 124).
- row 17: **fixed by me#92, dropped.** Measured (D17): `(sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3
  script -qfec 'me sysw pack' /dev/null 2>/dev/null | grep -c zzsecretzz` prints `0`.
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
    pack` and `sysw wipe`: stdout, every stderr line, every gate (world-readable, terminal) and the exit code are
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
D3. `seal` needs `--out FILE` (its UF2 never goes to stdout), so `seal` with `--out -` is refused, judged from argv
    before anything is read, exit 64 (USAGE): `me: seal needs --out FILE: the UF2 is never written to stdout (--out
    - is stdout and does not count)` (R6, R7). This is J6's "a verb … that requires `--out FILE` refuses `--out -`
    with exit 64 and its existing text, widened": `seal`'s existing text is clap's missing-argument text, which
    cannot be widened, and mapping `-` to none and re-parsing argv (today's requirement check, `main.rs:2004-2013`)
    would find `--out` present and exit 64 with no line at all. Spec delta §3.3 adds `me seal` beside `ms hashlock
    --random` in J6.
D4. `bundle --manifest -` is unchanged: a file named `-` (R11, pin). §6j J6 names `--out`; `--manifest` is filed
    in §8 (`me-bundle-manifest-dash-is-file`).
D5. `--out --allow-argv-secret` already fails at clap with `error: a value is required for '--out <FILE>' but none
    was supplied` (measured, exit 64): `me`'s argv guard refuses and never substitutes a `-` placeholder, so ms's
    D4 has no `me` case.

### J8 same file, replace notice

D6. An output file that is the same file as the `--in` file (`same_file(Endpoint::Path(out), &[Endpoint::Path(in)])`
    of `mnemonic_io_lib::write`, already imported at `main.rs:3050`: the same path, a symlink or a hard link) is
    refused with exit 8 (REFUSED) and `<D>` on stderr, before the input is read: `sysw pack --in F --out F` (R20
    sealed, R21, R22 symlink, R23 hard link), the converter `--in F --out F` (R24), `seal --in F --out F` (R25),
    `bundle --in F --manifest F` (R26, <out> `--manifest`). The input file is unchanged. `--in -` (stdin) is never
    compared (R27: exit 0, the file is replaced and D7's line printed); argv records have no file. Order: each verb
    checks it immediately before its input read, after every check that precedes the read today, so no other
    refusal moves (the converter after its output-mode check, `seal` after its `--iterations` check and the
    argv-or-`--in` refusal, `sysw pack` before its record read, `bundle` before its read).
D7. Replace notice. When the output file names an existing regular file (`out_state(path)` is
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
D9. `seal`'s CRLF refusal (`me: record 0 contains '\r', which is the record separator`, R57, pin) is unchanged:
    `SPEC_encrypted_payload_delivery` refuses a CR in a record, and reconciling that with J4's CRLF clause is filed
    in §8 (`me-seal-crlf-refused`). No joined-lines line is added anywhere: `bundle`, `seal` and `sysw pack` read
    many records by design, and the converter does not join lines (it refuses an interior line break with its own
    text, `non-canonical md1: interior separator '\n' at byte N`, measured), so J4's "(its lines are joined)" would
    be false.

### J3 terminal hint

D10. When a stdin read finds stdin on a terminal, `me` first turns echo off where the read is a secret read (below),
    then prints one stderr line, then reads:
    `me: reading <what> from stdin — end with Ctrl-D.` + ` (Or give it with --in FILE.)` where `--in` reads the
    same input from a file + ` (typing is hidden)` when echo was turned off.

    | read | <what> | `(Or give it with --in FILE.)` | echo off | row |
    |---|---|---|---|---|
    | converter, `ndef` | `the md1, mk1 or mt1 string` | yes | yes | R62, R63, R66 |
    | `bundle` | `the public strings, one per line,` | yes | yes | R60, R61, R67 |
    | `seal` | `the records to seal, one per line,` | yes | yes | R64, R65 |
    | `sysw pack` (records; `-` among argv) | `the records, one per line,` | yes | yes (as today) | R68 |
    | `sysw pack --as` | `the wallet descriptor` | yes | yes | R74 |
    | `sysw show -` | `the container` | no | yes | R69, R73 |
    | `sysw show --path-stdin` | `the container file name` | no | no | R70 |

    So the `bundle` line is `me: reading the public strings, one per line, from stdin — end with Ctrl-D. (Or give
    it with --in FILE.) (typing is hidden)`. Echo is off for every read whose class `me` learns only after reading
    it (§6j J3's second clause: a typed `ms1` reaches the converter, `bundle` and `seal` before they classify it;
    a container may be unsealed); the file name is not secret. `sysw show`'s FILE is a positional, not a flag, so
    its two lines end after `Ctrl-D.` as J3 says for an input with no file flag. When echo cannot be turned off,
    `tty_echo::ECHO_SHOWN_WARNING` is printed first, as `sysw pack` does today, and the line ends without ` (typing
    is hidden)`. The `sysw pack` line replaces me#92's (`… records from stdin, one per line — … (Or pass them with
    --in FILE, or on argv.) …`): J3 rules the `--in` form exactly, and the old line does not match J3's test
    pattern. Not printed: off a terminal (R71, pin), for `--in <tty path>` (a path, not stdin), for the
    `--passphrase-ask` prompt (its own label; out of scope). Order: after D6, immediately before the read.
D11. One helper does it: `read_stdin_raw`'s terminal block (`main.rs:5400-5416`) becomes `stdin_hint(what,
    file_flag: bool, hide: bool) -> Option<tty_echo::EchoOff>`, called by `read_stdin_raw` (which gains the <what>
    argument so `--as` passes `the wallet descriptor`), by the converter, `bundle` and `seal` readers before their
    `read_to_zeroizing` of stdin, and by `read_show_container`'s two stdin reads. The guard lives until the read
    returns.

## 3. Changes

### 3.1 Code (`crates/me-cli/src/main.rs`, lines at 5b8cc898)

- `apply_root_options` (1897): D1/D2 after the merge loop (2002) and before the `seal` requirement (2004), and before
  the `None => return Ok(())` arm for the converter; D3 for `seal`.
- `write_out` (3139): D7 on `Ok`, from the `before` it already computes.
- Converter read (2430-2445), `run_bundle_cli` read (2572-2584), `seal` read (2692-2703): D6 before the read, D10 at
  the read, D8 after it.
- `read_stdin_raw` (5391) and `read_show_container` (631): D10/D11. `sysw pack`'s `Records` reader: D6 before
  `read_stdin_raw`/the `--in` read.
- `seal`'s `Command::Seal` doc and `EXIT_SEAL` (74): §3.2.

### 3.2 Help text (`--help`; lines at 5b8cc898)

- Lines 40 and 103 (the old text is on exactly these two lines; both are replaced), old `/// Write the NDEF bytes
  to this file (default: --stdout off => requires --out or an encoding flag).` -> new `/// Write the NDEF bytes to
  this file (default: --stdout off => requires --out or an encoding flag). \`-\` is no file, as if --out were not
  given. A file that is the --in file is refused (exit 8); replacing a file prints \`me: replaced FILE\`.`
  (indentation as each line has it).
- Line 138, old `        /// Write the manifest JSON to this file instead of stdout.` -> new `        /// Write the
  manifest JSON to this file instead of stdout. A file that is the --in file is refused (exit 8); replacing a file
  prints \`me: replaced FILE\`.`
- Line 201, old `        /// requirement after that merge, with clap's own text.` -> new `        /// requirement
  after that merge, with clap's own text. \`--out -\` is refused (exit 64): the UF2 is never written to stdout.
  A file that is the --in file is refused (exit 8); replacing a file prints \`me: replaced FILE\`.` (wrapped at
  the file's width).
- Line 342, old `        /// Write the blob here instead of stdout.` -> new `        /// Write the blob here instead
  of stdout. \`-\` is stdout, as if --out were not given. A file that is the --in file is refused (exit 8);
  replacing a file prints \`me: replaced FILE\`.`
- Line 486-487, old `    Wipe {` + newline + `        #[arg(long, value_name = "FILE")]` -> new `    Wipe {`,
  `        /// Write the image here (0600) instead of stdout. \`-\` is stdout, as if --out were not given;
  replacing a file prints \`me: replaced FILE\`.`, `        #[arg(long, value_name = "FILE")]`.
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
  stdin — end with Ctrl-D.\`, then \` (Or give it with --in FILE.)\` where \`--in\` reads the same input, then \`
  (typing is hidden)\` when echo was turned off; echo is off for every read but \`--path-stdin\`'s file name. The
  <what> table is FIX_stdio_contract D10.`

### 3.4 CHANGELOG (`crates/me-cli/CHANGELOG.md`, `## [Unreleased]`, `### Fixed`, a new first item)

"- **The script contract (§6j J3, J4, J6, J8).** `--out -` is stdout, as if `--out` were not given, on the converter,
`sysw pack` and `sysw wipe` (it used to create a file named `-`); `seal` refuses it (exit 64). An `--out` or
`--manifest` that is the `--in` file is refused (exit 8). Replacing an existing file prints `me: replaced <path>`.
One leading UTF-8 BOM is ignored by the converter, `bundle` and `seal`. A stdin read at a terminal prints one line
saying what it reads and how to end it, and `seal`, the converter, `bundle` and `sysw show -` read it with echo
off."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `me sysw pack/wipe … --out -` | exit 0, file `./-` | stdout, as without `--out` (D1) |
| `me [ndef] … --out -` | exit 0, file `./-`, `me: wrote 32 NDEF bytes to -` | as without `--out`: exit 64 `me: choose an output mode: …` (D1) |
| `me seal … --out -`, `me --out - seal …` | exit 0, file `./-` | exit 64, `me: seal needs --out FILE: the UF2 is never written to stdout (--out - is stdout and does not count)` (D3) |
| `--in F --out F` (`sysw pack`, converter, `seal`), `bundle --in F --manifest F`; also a symlink or hard link | exit 0, F replaced | exit 8, `<D>`, F unchanged (D6) |
| an existing `--out`/`--manifest` file replaced | silent | stderr `me: replaced <path>` (D7) |
| BOM-led input to the converter, `bundle`, `seal` | exit 2 | as without the BOM (D8) |
| stdin read at a terminal | silent wait (`sysw pack`: me#92's line) | the D10 line; echo off as D10 says |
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
row marked pin passes today and must still pass. A `D` row is a dropped architect row's measurement. RED output is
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
| R11 | `me bundle --manifest -` (pin, D4) | `me: wrote manifest to -`, file | unchanged |
| R20 | `printf '%s\n' "$PH" > s; me sysw pack --in s --out s` (§6j J8 test) | exit 0, sealed card, `s` replaced | exit 8, `<D>` (`--out`), `s unchanged` |
| R21 | `printf 'text:6869\n' > s; me sysw pack --in s --no-passphrase --out s` | exit 0, card | exit 8, stderr `<D>`, `s unchanged` |
| R22 | `ln -s s l; … --in s --out l` | exit 0, `s` replaced | as R21 |
| R23 | `ln s h; … --in s --out h 2>&1 \| tail -1; ls` | `re-print it with: me sysw show h`, `h`, `s` | `<D>`, `h`, `s` (exit 0: `ls`) |
| R24 | `me --in m.txt --out m.txt` | exit 0, m.txt replaced | exit 8, stderr `<D>`, `m.txt unchanged` |
| R25 | `me seal --in t.txt --out t.txt` | exit 0, t.txt replaced | exit 8, stdout `<D>`, `t.txt unchanged` |
| R26 | `me bundle --in m.txt --manifest m.txt` | exit 0, m.txt is the manifest | exit 8, stderr `<D>` (`--manifest`), `m.txt unchanged` |
| R27 | `me sysw pack --in - --no-passphrase --out s < s` | `re-print it with: me sysw show s` | `me: replaced s`, `          re-print it with: me sysw show s` |
| R30 | `printf old > r.bin; … --out r.bin 2>&1 >/dev/null \| grep -c '^me: replaced r.bin$'` (J8 test form) | `0` | `1` |
| R31 | the same, full stderr | 8 card lines | `sealing:` 3 lines, `strength: …`, `me: replaced r.bin`, `packed:   1 record`, the record line, `digest: …`, `re-print it with: me sysw show r.bin` |
| R32 | `printf old > r.ndef; … \| me --out r.ndef` | `me: wrote 32 NDEF bytes to r.ndef` | `me: replaced r.ndef`, then that line |
| R33 | `printf old > r.uf2; … \| me seal --out r.uf2 … \| head -3` | `me: wrote 512 bytes to r.uf2`, blank, `passphrase — …` | `me: replaced r.uf2`, `me: wrote 512 bytes to r.uf2`, blank |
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
| R56 | two BOMs + MD1 `\| me bundle` (pin) | exit 2, `me: cannot classify input: unrecognized HRP …` | unchanged |
| R57 | MD1 + CRLF `\| me seal --out a.uf2` (pin, D9) | exit 2, `me: record 0 contains '\r', which is the record separator` | unchanged |
| R58 | BOM + `text:6869` `\| me sysw pack …` (pin) | exit 0 | unchanged |
| R60 | `sleep 4 \| timeout 2 script -qfec 'me bundle' /dev/null \| grep -c 'me: reading .* from stdin — end with Ctrl-D'` (§6j J3 test form) | `0` | `1` |
| R61 | `'me bundle'`, `grep -c -F` the D10 `bundle` line | `0` | `1` |
| R62 | `'me --hex'`, `-F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R63 | `'me ndef --hex'`, R62's text | `0` | `1` |
| R64 | `'me seal --out sealx.bin'`, `-F 'me: reading the records to seal, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R65 | `(sleep 1; printf 'zzsecretzz\n'; sleep 3) \| timeout 3 script -qfec 'me seal --out sealx.bin' /dev/null 2>/dev/null \| grep -c zzsecretzz` (§6j J3 test) | `1` | `0` |
| R66 | the same with `'me --hex'` | `1` | `0` |
| R67 | the same with `'me bundle'` | `1` | `0` |
| R68 | `'me sysw pack --no-passphrase --out a.bin'`, `-F 'me: reading the records, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R69 | `'me sysw show -'`, `-F 'me: reading the container from stdin — end with Ctrl-D. (typing is hidden)'` | `0` | `1` |
| R70 | `'me sysw show --path-stdin'`, `tr -d '\r' \| grep -c -x -F 'me: reading the container file name from stdin — end with Ctrl-D.'` | `0` | `1` |
| R71 | `me bundle < /dev/null 2>&1 \| grep -c 'from stdin'` (pin) | `0` | `0` |
| R73 | the R65 form with `'me sysw show -'` | `1` | `0` |
| R74 | `'me sysw pack --as md1 --no-passphrase --out a.bin'`, `-F 'me: reading the wallet descriptor from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| D17 | the R65 form with `'me sysw pack'` (row 17, dropped) | `0` | `0` |
| D38 | `me sysw show /nonexistent 2>&1 \| grep -c /nonexistent; me sysw show /nonexistent` (row 38, dropped) | `0`, exit 32 `me: cannot read the FILE argument: …` | unchanged |

RED rows run: 69 (R0, 54 R rows, 12 O rows, 2 D rows), all as printed, on `5b8cc898`; two full runs gave identical
output. Of the 54 R rows, 46 are RED today and 8 are pins whose GREEN equals RED: R9, R11, R36, R41, R56, R57, R58,
R71.

## 6. Tests

New file `crates/me-cli/tests/stdio_contract.rs`, one test per R row, named `stdio_r<N>_<what>` exactly:
`stdio_r1_out_dash_card_names_no_file`, `stdio_r2_out_dash_is_stdout_pack`, `stdio_r3_out_dash_is_stdout_region`,
`stdio_r4_out_dash_is_no_out_converter`, `stdio_r5_out_dash_is_no_out_ndef`, `stdio_r6_seal_out_dash_refused`,
`stdio_r7_seal_root_out_dash_refused`, `stdio_r8_out_dash_is_stdout_wipe`, `stdio_r9_dot_slash_dash_is_a_file`,
`stdio_r10_out_dash_keeps_the_terminal_gate`, `stdio_r11_manifest_dash_is_a_file`,
`stdio_r20_same_file_refused_pack_sealed`, `stdio_r21_same_file_refused_pack`, `stdio_r22_same_file_refused_symlink`,
`stdio_r23_same_file_refused_hard_link`, `stdio_r24_same_file_refused_converter`,
`stdio_r25_same_file_refused_seal`, `stdio_r26_same_file_refused_manifest`, `stdio_r27_stdin_is_never_the_same_file`,
`stdio_r30_replaced_line_spec_row`, `stdio_r31_replaced_line_before_packed`, `stdio_r32_replaced_line_converter`,
`stdio_r33_replaced_line_seal`, `stdio_r34_replaced_line_wipe`, `stdio_r35_replaced_line_manifest`,
`stdio_r36_no_replaced_line_for_a_new_file`, `stdio_r37_replaced_path_single_quoted`,
`stdio_r38_replaced_leading_dash_gets_dot_slash`, `stdio_r39_replaced_unprintable_path_named_by_flag`,
`stdio_r40_replaced_symlink_named_as_given`, `stdio_r41_no_replaced_line_on_a_failed_write`,
`stdio_r50_bom_bundle_stdin`, `stdio_r51_bom_bundle_in_file`, `stdio_r52_bom_converter_stdin`,
`stdio_r53_bom_converter_in_file`, `stdio_r54_bom_seal_stdin`, `stdio_r55_bom_seal_in_file`,
`stdio_r56_second_bom_kept`, `stdio_r57_seal_crlf_still_refused`, `stdio_r58_bom_pack_unchanged`,
`stdio_r60_tty_hint_spec_row`, `stdio_r61_tty_hint_bundle`, `stdio_r62_tty_hint_converter`, `stdio_r63_tty_hint_ndef`,
`stdio_r64_tty_hint_seal`, `stdio_r65_seal_typed_record_not_echoed`, `stdio_r66_converter_typed_string_not_echoed`,
`stdio_r67_bundle_typed_string_not_echoed`, `stdio_r68_tty_hint_pack`, `stdio_r69_tty_hint_show_dash`,
`stdio_r70_tty_hint_path_stdin`, `stdio_r71_no_hint_off_a_terminal`, `stdio_r73_show_dash_typed_not_echoed`,
`stdio_r74_tty_hint_pack_as`.
Each R test with an O row runs the O form in the same test and asserts equal stdout, stderr and exit. The tty rows
(R60-R70, R73, R74) follow `tests/sysw_pack_tty_echo.rs`'s `typed_under_pty` pattern (script(1) on a pty, then
`stty -a` to see echo restored where the row types), are `#[cfg(unix)]`, and assert on what the terminal displayed;
R71 runs with stdin `/dev/null`. Unit tests in `main.rs`: `replaced_line_uses_shell_word` (`r.bin`, `-r.bin` ->
`./-r.bin`, `a b.bin` -> `'a b.bin'`, a tab -> `the --out file`) and `out_dash_maps_to_none_before_seal_check`.

Tests that change (found by grep of `crates/me-cli/tests` and `src` for the old texts, for `--out` on an existing
file, and for `--in F` with `--out F`):
- `tests/sysw_pack_tty_echo.rs` asserts `contains("(typing is hidden)")` and stays; no test pins me#92's whole line
  (`grep -rn 'reading records from stdin' crates/me-cli/tests` is empty).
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
  it, exit 64; `bundle --manifest -` is a file named `-`). An `--out` or `--manifest` that is the same file as the
  `--in` file (the same path, a symlink or a hard link) is refused before anything is read (exit 8); stdin (`--in
  -`) never counts. Replacing an existing file prints `me: replaced <path>` on stderr."
- line 45, after the row `| Streams | … goes to stderr |`, a new row: "| Stdin | At a terminal, a read from stdin
  first prints one line on stderr naming what it reads, for example `me: reading the md1, mk1 or mt1 string from
  stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)`; every read but `sysw show
  --path-stdin`'s file name is read with echo off. One leading UTF-8 byte-order mark is ignored in a string or
  record read from `--in` or stdin |"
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
- `- [arch6j-r2-s1-me-seal-echo] status=closed@<GREEN sha> grade=I kind=secret owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md refs=rvin-dash-me-m7-seal-in-dash-echo repo=mnemonic-engrave :: me seal reads stdin at a terminal with echo off (§6j J3 test row; R65) (2026-12-09: fixed).`
- `- [me-converter-bundle-tty-echo] status=closed@<GREEN sha> grade=M kind=secret owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: the converter and bundle showed a typed string at a terminal before classifying it, so a typed ms1 reached the screen before its refusal (R66, R67: 1 at 5b8cc898); D10 reads with echo off (2026-12-09: fixed).`
- `- [me-sysw-show-dash-tty-echo] status=closed@<GREEN sha> grade=N kind=secret owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: me sysw show - echoed typed bytes at a terminal (R73: 1 at 5b8cc898); D10 reads with echo off (2026-12-09: fixed).`
- `- [me-bundle-manifest-dash-is-file] status=open grade=N kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: bundle --manifest - writes a 0600 file named - (R11); §6j J6 names only --out, and the manifest's default is already stdout, so a ruling on whether --manifest - means stdout is owed.`
- `- [me-seal-crlf-refused] status=open grade=N kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-engrave :: seal refuses a CRLF record stream (me: record 0 contains '\r', R57) while §6j J4 says me records tolerate CRLF and sysw pack does; SPEC_encrypted_payload_delivery refuses a CR, so the two specs need reconciling.`
- `- [ms-run-rows-fd0] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: ms design/FIX_stdio_contract.run-rows.sh reads its rows on fd 0; in one me run with pty rows two rows went missing; the me copy reads on fd 3 and gives every row stdin /dev/null.` (for ms `design/FOLLOWUPS.md`)

The coordinator's `status/secret-criticals.md` rows `arch6j-r2-s1-me-seal-echo` (I) and
`rvin-dash-me-m7-seal-in-dash-echo` (M) close with the GREEN commit; `me-converter-bundle-tty-echo` (M) and
`me-sysw-show-dash-tty-echo` (N) need rows.

SECRET lines:
- `SECRET id=arch6j-r2-s1-me-seal-echo grade=I repo=mnemonic-engrave at=crates/me-cli/src/main.rs:2700@5b8cc898 :: me seal reads stdin at a terminal with echo on (R65 prints 1); a typed seed shows on screen and in scrollback; fixed by D10 here.`
- `SECRET id=me-converter-bundle-tty-echo grade=M repo=mnemonic-engrave at=crates/me-cli/src/main.rs:2442@5b8cc898 :: the converter (2442) and bundle (2581) read a terminal with echo on; a typed ms1 is shown before it is refused (R66, R67 print 1); fixed by D10 here.`
- `SECRET id=me-sysw-show-dash-tty-echo grade=N repo=mnemonic-engrave at=crates/me-cli/src/main.rs:636@5b8cc898 :: sysw show - reads a terminal with echo on (R73 prints 1); a container is not typed in practice; fixed by D10 here.`
No other path here moves key material: D1 sends to stdout exactly what omitting `--out` sends, with its gates; D3
and D6 refuse before reading; D7 prints a path the holder typed; D8 removes one fixed character.

## 9. Gate

The repo's full gate on the GREEN head: coordinator `scripts/build-gate.sh` for `[mnemonic-engrave]` (`cargo fmt
--check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo nextest run --locked --no-fail-fast` with the
seedhammer submodule and Go on PATH; the `minisign-pin`, `docs-only-test` and `shared-ci` extras), or a
`gate-receipt.sh check` exit 0 on that head; plus the 69 rows re-run on
the GREEN binary with `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`, each R row matching its GREEN column (an R row with
an O row equal to it byte for byte), pins and D rows unchanged.

## Appendix: RED run at 5b8cc898 (verbatim runner output; each stream capped at 12 lines)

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
$ printf '%s\r\n' md1yqpqqxqq8xtwhw4xwn4qh | me seal --out a.uf2
exit=2
--- stdout
--- stderr
me: record 0 contains '\r', which is the record separator
### R58
$ printf '\xef\xbb\xbftext:6869\n' | me sysw pack --no-passphrase --out a.bin 2>&1 | tail -1
exit=0
--- stdout
          re-print it with: me sysw show a.bin
--- stderr
### R60
$ sleep 4 | timeout 2 script -qfec 'me bundle' /dev/null | grep -c 'me: reading .* from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R61
$ sleep 4 | timeout 2 script -qfec 'me bundle' /dev/null | grep -c -F 'me: reading the public strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R62
$ sleep 4 | timeout 2 script -qfec 'me --hex' /dev/null | grep -c -F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R63
$ sleep 4 | timeout 2 script -qfec 'me ndef --hex' /dev/null | grep -c -F 'me: reading the md1, mk1 or mt1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R64
$ sleep 4 | timeout 2 script -qfec 'me seal --out sealx.bin' /dev/null | grep -c -F 'me: reading the records to seal, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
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
$ sleep 4 | timeout 2 script -qfec 'me sysw pack --no-passphrase --out a.bin' /dev/null | grep -c -F 'me: reading the records, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R69
$ sleep 4 | timeout 2 script -qfec 'me sysw show -' /dev/null | grep -c -F 'me: reading the container from stdin — end with Ctrl-D. (typing is hidden)'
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
$ sleep 4 | timeout 2 script -qfec 'me sysw pack --as md1 --no-passphrase --out a.bin' /dev/null | grep -c -F 'me: reading the wallet descriptor from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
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
### D38
$ me sysw show /nonexistent 2>&1 | grep -c /nonexistent; me sysw show /nonexistent
exit=32
--- stdout
0
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
