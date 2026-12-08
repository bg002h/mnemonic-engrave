# FIX_in_dash_stdin: `--in -` reads stdin; `me sysw show -` and `--path-stdin` (§6j J1)

Small-fix track. Repo mnemonic-engrave, branch `fix/in-dash-stdin-1208` from master `4c3a7cd4`. Crate `me-cli`
(`src/main.rs`). One new flag, `me sysw show --path-stdin`, ruled by Brian 2026-12-08 and specified in §6j J1 (its
texts are quoted from there). No new exit code.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Sources that bind:
- Brian 2026-12-08 (coordinator `memory/in-dash-is-stdin-1208.md`): `-` is stdin for every input-file flag;
  a file named `-` is `./-`; `me sysw show` gains `--path-stdin`.
- `design/SPEC_constellation_cli_uniformity.md` §6j **J1** at `54ec8838` (branch `design/me-stdio-6j-1208`; this
  repo). The `me sysw show` and `--path-stdin` paragraph is quoted in §2 D4-D7.
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §B rows 5 and 8 (`bundle`, `sysw pack` `--in -`;
  `sysw show` FILE `-`).

Scope boundary: J1 only. J2 (a second stdin reader refused, exit 64; `me sysw pack --in - -` is named there) goes
to `design/FIX_stdio_contract.md`; §2 D3 says what two readers do meanwhile. J3 (prompts and echo at a terminal)
is unchanged: `--in -` and `sysw show -` read stdin exactly as the stdin channel does today.

**No STOP is open.**

## 1. The defect (measured at 4c3a7cd4)

`--in -` opens a file named `-`: `me: cannot read the --in file: No such file or directory (os error 2)`, exit 32,
on bare `me` and `me ndef` (`main.rs:2349`), `me bundle` (`:2488`), `me seal` (`:2607`) and `me sysw pack`
(`read_records`, `:5158`) (R1-R5, R7, R22). `me sysw show -` opens a file named `-`: `me: cannot read the FILE
argument: …`, exit 32 (`:3855`; R8, R17). `--path-stdin` does not exist: clap exit 64 (R9-R15, R18).

## 2. The rule (decided here; every point is in a RED row)

D1. `--in -` is the stdin channel: every verb that takes `--in` reads stdin where it would read the file, through
    the same reader, texts and exit codes it uses when `--in` is absent (R1-R5 = O1-O5; R7 = O7 `me: no records on
    stdin: …`, exit 2; R22 = O22 `me: no input given …`, exit 2). `--in ./-` is the file (R20).
D2. `--in -` still counts as "`--in` given" for every check that asks whether `--in` is present: records on argv
    with `--in -` keep today's refusal `me: pass records on argv OR via --in, not both` (exit 64) on `sysw pack`
    (R6, which is J2's `me sysw pack --in - -`) and on `seal` (R21); with `--as`, the §5.1 single-document check
    keeps its own text. Only the read changes.
D3. Two stdin readers (J2's case) until `FIX_stdio_contract`: D2 covers every `--in -` pair `me` has (`--in -`
    plus a `-` record, plus argv records). `sysw show` reads one input. No value is made from an empty read: an
    empty stdin is refused as an empty input (R7, R17, R22).
D4. `me sysw show -` reads the container's bytes from stdin and prints what `me sysw show FILE` prints for the same
    bytes (R8 = O8). The bytes are read with `std::io::Read::read_to_end` into a `Vec<u8>`, as `std::fs::read` reads FILE: not
    `read_to_zeroizing` or `read_stdin_raw`, which refuse bytes that are not UTF-8, and a sealed container's
    ciphertext is not UTF-8 (R23). An empty stdin is an empty container: `me: not a systemwide container: TooShort(0)`, exit 2
    (R17 = O17). A failed stdin read prints `me: cannot read stdin: <error>` (the text the other verbs print). The
    texts that say "this file" (truncated, non-UTF-8 public section) are unchanged for stdin. `./-` is the file
    (R16).
D5. `me sysw show --path-stdin` (§6j J1, verbatim rules): "reads all of stdin, splits it into lines at LF (a CR
    before the LF is removed) and drops empty lines. Exactly one line must remain; it is the name byte for byte
    (spaces kept, and a name `-` is the file named `-`: no flag parsing applies to it)." The file is then read and
    shown as `me sysw show FILE` shows it (R9, R14, R18). A last line with no LF is a line.
D6. Its refusals, exit 2, with `me`'s `me: ` prefix (decided here: every `me` error line carries it):
    `me: --path-stdin read an empty file name.` when no line remains (R10); `me: --path-stdin reads one file
    name; stdin held <n> lines. Run one per name, for example: while IFS= read -r f; do printf '%s\n' "$f" | me
    sysw show --path-stdin; done` when more than one remains, `<n>` the count of lines left after empty lines are
    dropped (R11, `<n>` = 2). One line on stderr each.
D7. Errors name "the file named on stdin", never the path (§6j, J9): a read failure prints `me: cannot read the
    file named on stdin: <error>` with today's read exit code (R15: ENOENT, exit 32, as O15's 32). A failed read
    of stdin itself prints `me: cannot read stdin: <error>` (exit per `read_err_code`). On Windows a name that is
    not UTF-8 cannot be a path: `me: --path-stdin read a file name that is not UTF-8.`, exit 2 (decided here; on
    Unix the bytes are the name, `OsStr::from_bytes`). Not runnable by the Linux runner; unit-tested on the
    conversion function.
D8. `--path-stdin` conflicts with FILE and with `-` (FILE `-` is a FILE): clap's conflict error, exit 64 (R12,
    R13). Neither given: clap's missing-argument error, exit 64 (as today's `me sysw show`). `--path-stdin`
    gives no prompt at a terminal (J3 is out of scope).
D9. `me -`, `me bundle -` and `me sysw wipe -` stay clap errors, exit 64: none of them has an input positional
    (R19 pins `bundle -`).

## 3. Changes

### 3.1 Code (`crates/me-cli/src/main.rs`)

- `:2349` (converter), `:2488` (`run_bundle_cli`), `:2607` (`run_seal_cli`): a `--in` of exactly `-` takes the
  existing stdin branch (D1); the `in_path.is_some()` checks are unchanged (D2).
- `read_records` (`:5158`): with no argv records, `--in -` falls through to the stdin channel (`read_stdin_raw`,
  `no_records_guard(…, None)`); the argv branch is unchanged (D2).
- `SyswCmd::Show` (`:496`, `:3854`): `file: Option<PathBuf>` (required unless `--path-stdin`) and `path_stdin:
  bool` (conflicts with `file`); D4-D8.
- `me_grammar` (`:2013`): after `names.insert(a.to_string());` add
  `if a.is_positional() { for v in a.get_value_names().unwrap_or_default() { names.insert(format!("<{v}>")); } }`.
  FILE is no longer clap-required, so `a.to_string()` is `[FILE]` while clap's missing-argument context names
  `<FILE>`; without this line `me sysw show` with neither input prints `one or more required arguments were not
  provided (not echoed)` in place of today's text (D8, R24).
- The comment at `:5203-5208` ("`sysw show`'s positional is a container FILE path … so `-` stays a clap or ENOENT
  error on all four") is rewritten to name three surfaces (`me`, `bundle`, `sysw wipe`) and say that `sysw show -`
  reads the container from stdin (§6j J1).

### 3.2 Help text (W1 = " `-` reads stdin; a file named `-` is `./-`.")

| site | old (exact; count in `main.rs`) | new |
|---|---|---|
| `Cli::r#in` and `Ndef::r#in` | `/// Read the input string from this file instead of stdin.` (2, both changed) | `/// Read the input string from this file instead of stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `Bundle::r#in` | `/// Read newline-separated public strings from this file instead of stdin.` (1) | `/// Read newline-separated public strings from this file instead of stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `Seal::in_path` | `/// stdin when neither this nor argv records are given.` (1) | `/// stdin when neither this nor argv records are given. `-` reads stdin; a file named `-` is `./-`.` |
| `Pack::r#in` | `/// Read newline-separated records from this file instead of argv.` (1) | `/// Read newline-separated records from this file instead of argv. `-` reads stdin; a file named `-` is `./-`.` |
| `Show` | `    Show { file: std::path::PathBuf },` (1) | `file` gains the doc `/// The container file. `-` reads stdin; a file named `-` is `./-`.`; `path_stdin` gets `/// Read the container's file name from stdin instead: one line, taken byte for byte (a name `-` is the file named `-`).` (W-me1) |

### 3.3 Spec delta (each old matches once in its file, measured at 4c3a7cd4)

`design/SPEC_constellation_cli_uniformity.md` §6b:
- old: "- `--in FILE` — read the tool's **own input material** from a file. "Own input"
  new: "- `--in FILE` — read the tool's **own input material** from a file; `--in -` reads stdin (§6j J1). "Own
  input"

`design/SPEC_systemwide_payloads.md` §5.6:
- old: "me sysw show   FILE" (the synopsis line)
  new: "me sysw show   FILE | - | --path-stdin"
- old: "`me: pass records on argv OR via --in, not both`, exit 2. |"
  new: "`me: pass records on argv OR via --in, not both`, exit 2. `--in -` reads the records from stdin (§6j J1),
  and still counts as `--in` for this refusal. |"
- old: "they still hold** without a machine"
  new: "they still hold** (`me sysw show -` reads it from stdin; `--path-stdin` reads its name from stdin, §6j
  J1) without a machine"

### 3.4 Spec delta for `mt` (`design/SPEC_mt_v0_1.md`; this repo holds the master copy)

mnemonic-tx `design/FIX_in_dash_stdin.md` §3.3 (branch `fix/in-dash-stdin-1208`, `ef323e0`) lists three rows to
apply here first and then re-sync to mnemonic-tx. Each old matches once in this repo's copy (measured at
4c3a7cd4):
- old "`--in <path>`, or `-`; split, stripped" -> new "`--in <path>`, `--in -` or `-`; split, stripped".
- old "| `--in <path>` | a path; **stdin** when absent |" -> new "| `--in <path>` | a path, or `-` for stdin;
  **stdin** when absent |".
- old "| `--transaction <psbt\|hex>` | on `verify` |" -> new "| `--transaction <psbt\|hex>` | on `verify`; a path,
  or `-` for stdin |".
They land in this repo's GREEN commit of this fix; mt's copy re-syncs after it.

### 3.5 CHANGELOG (`crates/me-cli/CHANGELOG.md`, `## [Unreleased]`: new `### Fixed` and `### Added` headings after `### Changed`)

Fixed: "- **`--in -` reads stdin** (§6j J1) on `me`, `ndef`, `bundle`, `seal` and `sysw pack`, as no `--in` does;
it used to open a file named `-` (exit 32). `me sysw show -` reads the container from stdin. A file named `-` is
`./-`."
Added: "- **`me sysw show --path-stdin`** reads the container's file name from stdin, one line, byte for byte."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `me [ndef\|bundle\|seal\|sysw pack] --in -` | exit 32, `me: cannot read the --in file: …` | stdin, as with no `--in` (D1) |
| `me sysw show -` | exit 32, `me: cannot read the FILE argument: …` | the container read from stdin (D4) |
| `me sysw show --path-stdin` | exit 64 (no such flag) | D5-D8 |
| `--help` of the five `--in` flags and `sysw show` | §3.2 old | §3.2 new |

New texts (WORDING_REVIEW): W-me1 the `--path-stdin` help line; W-me2 `The container file.` (FILE's help, before
W1); W-me3 `me: cannot read the file named on stdin: <error>`; W-me4 `me: --path-stdin read a file name that is
not UTF-8.`; the `me: ` prefix on §6j's two `--path-stdin` texts (D6).

## 5. RED rows

Run under `bash -c` in a fresh empty directory with `target/debug/me` built at 4c3a7cd4 first on PATH, stdin
`/dev/null` unless the row redirects it (runner: coordinator-side `/scratch/cache/fix-in-dash-1208/run-rows.sh`;
rows: the committed `design/FIX_in_dash_stdin.rows.tsv`, exact bytes). Each row starts `set -o pipefail;` and
pipes stdout to `cat` where `me` would refuse a 0644 stdout file. The seal rows drop the generated passphrase
line (`grep -v "^    [a-z]"`), which is random per run. Fixtures: the public md1 template `md1yqpqqxqq8xtwhw4xwn4qh`
and the record `text:6869`. An `O` row gives the same input by the existing channel; its R row equals it after the
fix.

| row | command (abridged) | RED (today) | GREEN |
|---|---|---|---|
| R1 | `… \| me --in - --hex` | 32, `cannot read the --in file` | = O1 (0, the NDEF hex) |
| R2 | `… \| me ndef --in - --hex` | 32 | = O2 |
| R3 | `… \| me bundle --in -` | 32 | = O3 (0, the plate list and manifest) |
| R4 | `… \| me seal --in - --out s.bin` | 32 | = O4 (0, `me: wrote 512 bytes to s.bin` …) |
| R5 | `printf 'text:6869\n' \| me sysw pack --in - --no-passphrase --out a.bin && me sysw show a.bin` | 32 | = O5 |
| R6 | `… \| me sysw pack --in - --no-passphrase --out a.bin -` | 64, `pass records on argv OR via --in, not both` | unchanged (D2) |
| R7 | `me sysw pack --in - … < /dev/null` | 32 | = O7 (2, `me: no records on stdin: …`) |
| R8 | `me sysw show - < a.bin` | 32, `cannot read the FILE argument` | = O8 (0) |
| R9 | `printf './a.bin\n\n' \| me sysw show --path-stdin` | 64 | 0, O8's output |
| R10 | `printf '\n\r\n' \| me sysw show --path-stdin` | 64 | 2, `me: --path-stdin read an empty file name.` |
| R11 | `printf 'a.bin\nb.bin\n' \| me sysw show --path-stdin` | 64 | 2, D6's second text with `<n>` = 2 |
| R12 | `… \| me sysw show --path-stdin a.bin` | 64 (no such flag) | 64, clap's conflict error naming `--path-stdin` |
| R13 | `… \| me sysw show --path-stdin -` | 64 | 64, as R12 |
| R14 | `printf -- '-\n' \| me sysw show --path-stdin` (a container at `./-`) | 64 | 0, the container `./-` shown |
| R15 | `printf 'nope.bin\n' \| me sysw show --path-stdin` | 64 | 32, `me: cannot read the file named on stdin: No such file or directory (os error 2)` (O15 is today's FILE text, exit 32) |
| R16 | `me sysw show ./-` | 0 (pin) | unchanged |
| R17 | `me sysw show - < /dev/null` | 32 | = O17 (2, `me: not a systemwide container: TooShort(0)`) |
| R18 | `printf 'a b.bin\r\n' \| me sysw show --path-stdin` | 64 | 0, the container `a b.bin` shown |
| R19 | `… \| me bundle -` | 64 (pin) | unchanged |
| R20 | `me --in ./- --hex` (a file `./-`) | 0 (pin) | unchanged |
| R21 | `… \| me seal --in - --out s.bin <md1>` | 64, `pass records on argv OR via --in, not both` | unchanged (D2) |
| R22 | `me --in - --hex < /dev/null` | 32 | = O22 (2, `me: no input given …`) |
| R23 | `printf '<the BIP-39 all-zero phrase>\n' \| me sysw pack --out s.bin …; me sysw show - < s.bin > r.txt && me sysw show ./s.bin \| cmp - r.txt && head -1 r.txt` | 32, `cannot read the FILE argument` | 0, `sealed:   true` (a sealed container: its ciphertext is not UTF-8) |
| R24 | `me sysw show 2>&1 \| head -2` | 64, `error: the following required arguments were not provided:` / `  <FILE>` (pin) | unchanged |

RED rows run: 24 R rows plus 10 O rows (34), as printed, on 4c3a7cd4. Output in the appendix.

## 6. Tests

New file `crates/me-cli/tests/in_dash_stdin.rs`, one test per row, named `in_dash_r<N>_<what>`: `r1_converter`,
`r2_ndef`, `r3_bundle`, `r4_seal`, `r5_sysw_pack`, `r6_pack_dash_record_still_refused`, `r7_pack_empty_stdin`,
`r8_show_dash`, `r9_path_stdin`, `r10_path_stdin_empty`, `r11_path_stdin_two_lines`, `r12_path_stdin_conflicts_file`,
`r13_path_stdin_conflicts_dash`, `r14_path_stdin_name_dash`, `r15_path_stdin_missing_file_not_named`,
`r16_show_dot_slash_dash`, `r17_show_dash_empty`, `r18_path_stdin_spaces_crlf`, `r19_bundle_dash_unchanged`,
`r20_in_dot_slash_dash`, `r21_seal_argv_and_in_dash_refused`, `r22_converter_empty_stdin`, `r23_show_dash_sealed_container`, `r24_show_neither_input_unchanged` (each prefixed
`in_dash_`). R12/R13 assert exit 64, stderr holding `--path-stdin` and `cannot be used with`, and not the name.
R15 asserts stderr does not hold `nope.bin`. A unit test `path_stdin_name_from_bytes` covers D5's split (LF, CR
before LF, empty lines) and D7's Windows conversion (`cfg(windows)` refusal; `cfg(unix)` bytes kept).

Tests that change: `crates/me-cli/tests/dash_stdin.rs:195-224`
`the_four_surfaces_a_dash_cannot_occupy_are_unchanged` is renamed
`the_three_surfaces_a_dash_cannot_occupy_are_unchanged`; its `sysw show -` block (`:220-225`), the doc
comment's "four" and the module doc's :18-22 sentence, which drops `sysw
show` (three surfaces; `sysw show -` reads stdin, §6j J1) go; `sysw show -` is `in_dash_r17_show_dash_empty`.
`crates/me-cli/tests/no_argv_echo.rs:258` (`a_parse_error_names_the_position_and_never_the_text`, the
`sysw show c.bin c.bin` case): its `Usage: me sysw show <FILE>` becomes `Usage: me sysw show [OPTIONS] [FILE]`
(clap's usage once FILE is optional and `--path-stdin` exists; measured on the §3.1 definition).

## 7. Manual lockstep

`48-me.md` belongs to the toolkit FIX doc (mnemonic-toolkit `design/FIX_in_dash_stdin.md` §M-me).

## 8. Records

FOLLOWUPS: none new. SECRET: no new row (the echo below is the open row arch6j-r2-s1-me-seal-echo): `seal --in -` and `sysw pack --in -` read records (which may be secret) through
the existing stdin reader; `sysw pack --in -` reads through `read_stdin_raw` (echo off at a terminal); `seal --in -`
reads through `read_to_zeroizing`, echo ON at a terminal, as `me seal` with no `--in` does today (secret row
arch6j-r2-s1-me-seal-echo, fixed by the §6j J3 FIX, which covers `--in -` too), so `-` adds no copy or output; `--path-stdin` reads a file name, and D7 keeps it out of every message.

## 9. Gate

The coordinator gate `scripts/build-gate.sh` section `[mnemonic-engrave]` (the shared CI jobs pinned by
`ci/shared-ci.sha256`, `ci/code-docs-check.sh` included) on the GREEN head, plus the 24 R rows re-run on the GREEN
binary.

## Appendix: RED run at 4c3a7cd4 (verbatim runner output; each stream capped at 12 lines)

```
### R1
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --in - --hex | cat
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O1
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### R2
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef --in - --hex | cat
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O2
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me ndef --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### R3
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle --in - | head -4
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O3
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle | head -4
exit=0
--- stdout
{
  "tool": "me",
  "version": "0.15.0",
  "wallet_plates": 2,
--- stderr
me: backup needs 1 public plate, plus one ms1 plate per seed you hold:
me: NOTE — this md1 is a TEMPLATE: it carries the policy and NONE of the cosigner keys. The plate above cannot restore this wallet alone. You also need every cosigner's xpub — an mk1 card each, not counted here — or every seed.
  plate 1/1  md1 policy  → push via NFC & engrave
  (per seed)  ms1 secret  → TYPE ON DEVICE (New > Input Seed > CODEX32); never via this tool
### R4
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | { me seal --in - --out s.bin 2>&1 1>&3 | grep -v "^    [a-z]"; } 3>&1; r=$?; ls; exit $r
exit=32
--- stdout
me: cannot read the --in file: No such file or directory (os error 2)
--- stderr
### O4
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | { me seal --out s.bin 2>&1 1>&3 | grep -v "^    [a-z]"; } 3>&1; r=$?; ls; exit $r
exit=0
--- stdout
me: wrote 512 bytes to s.bin

passphrase — write this down and store it APART from the machine:


load:  picotool load --verify s.bin   (machine in BOOTSEL)
wipe:  picotool erase -r 0x10E00000 0x10E10000
s.bin
--- stderr
### R5
$ set -o pipefail; printf 'text:6869\n' | me sysw pack --in - --no-passphrase --out a.bin && me sysw show a.bin
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O5
$ set -o pipefail; printf 'text:6869\n' | me sysw pack --no-passphrase --out a.bin && me sysw show a.bin
exit=0
--- stdout
sealed:   false
pub_len:  9
ct_len:   0
identity: a9b719a8752a32991e0a8a33cfe96234bacb148666efef48cfc90c4089d48ada
records:  1
public record 0: free text
--- stderr
sealing:  NOT SEALED — no record in this payload is secret material, so there 
      is nothing to encrypt. The container is cleartext: anyone holding the file 
      can read it.
strength: no passphrase — BELOW the threshold
packed:   1 record
          record 0: free text (text:), 2 bytes — in the clear
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
          re-print it with: me sysw show a.bin
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
### R6
$ set -o pipefail; printf 'text:6869\n' | me sysw pack --in - --no-passphrase --out a.bin -; r=$?; ls; exit $r
exit=64
--- stdout
--- stderr
me: pass records on argv OR via --in, not both
### R7
$ set -o pipefail; me sysw pack --in - --no-passphrase --out a.bin < /dev/null; r=$?; ls; exit $r
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O7
$ set -o pipefail; me sysw pack --no-passphrase --out a.bin < /dev/null; r=$?; ls; exit $r
exit=2
--- stdout
--- stderr
me: no records on stdin: pass them on argv, with --in, or on stdin.
      An EMPTY input is what a FAILED upstream command leaves behind -- `mt encode --qr > rec.txt` writes nothing when it refuses -- so it is refused here rather than packed into a container that holds nothing and still flashes.
### R8
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out a.bin 2>/dev/null; me sysw show - < a.bin
exit=32
--- stdout
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
### O8
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out a.bin 2>/dev/null; me sysw show ./a.bin
exit=0
--- stdout
sealed:   false
pub_len:  9
ct_len:   0
identity: a9b719a8752a32991e0a8a33cfe96234bacb148666efef48cfc90c4089d48ada
records:  1
public record 0: free text
--- stderr
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
### R9
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out a.bin 2>/dev/null; printf './a.bin\n\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R10
$ set -o pipefail; printf '\n\r\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R11
$ set -o pipefail; printf 'a.bin\nb.bin\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R12
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out a.bin 2>/dev/null; printf 'a.bin\n' | me sysw show --path-stdin a.bin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R13
$ set -o pipefail; printf 'a.bin\n' | me sysw show --path-stdin -
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R14
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out ./- 2>/dev/null; printf -- '-\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R15
$ set -o pipefail; printf 'nope.bin\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### O15
$ set -o pipefail; me sysw show nope.bin
exit=32
--- stdout
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
### R16
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out ./- 2>/dev/null; me sysw show ./-
exit=0
--- stdout
sealed:   false
pub_len:  9
ct_len:   0
identity: a9b719a8752a32991e0a8a33cfe96234bacb148666efef48cfc90c4089d48ada
records:  1
public record 0: free text
--- stderr
digest:   c679 6b68 b993 bc10 793a 3de2 8b3d 46e0
### R17
$ set -o pipefail; me sysw show - < /dev/null
exit=32
--- stdout
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
### O17
$ set -o pipefail; : > e.bin; me sysw show e.bin
exit=2
--- stdout
--- stderr
me: not a systemwide container: TooShort(0)
### R18
$ set -o pipefail; printf 'text:6869\n' > p.txt; me sysw pack --in p.txt --no-passphrase --out 'a b.bin' 2>/dev/null; printf 'a b.bin\r\n' | me sysw show --path-stdin
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: me sysw show <FILE>

For more information, try '--help'.
### R19
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | me bundle -
exit=64
--- stdout
--- stderr
error: unexpected argument at position 2 (not echoed)

Usage: me bundle [OPTIONS]

For more information, try '--help'.
### R20
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > ./-; me --in ./- --hex | cat
exit=0
--- stdout
031dd1011954006d643179717071717871713878747768773478776e347168fe
--- stderr
### R21
$ set -o pipefail; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | { me seal --in - --out s.bin md1yqpqqxqq8xtwhw4xwn4qh 2>&1 1>&3 | grep -v "^    [a-z]"; } 3>&1; r=$?; ls; exit $r
exit=64
--- stdout
me: pass records on argv OR via --in, not both
--- stderr
### R22
$ set -o pipefail; me --in - --hex < /dev/null | cat
exit=32
--- stdout
--- stderr
me: cannot read the --in file: No such file or directory (os error 2)
### O22
$ set -o pipefail; me --hex < /dev/null | cat
exit=2
--- stdout
--- stderr
me: no input given (pipe an md1/mk1 string in, or --in FILE)
### R23
$ set -o pipefail; printf 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about\n' | me sysw pack --out s.bin >/dev/null 2>&1; me sysw show - < s.bin > r.txt && me sysw show ./s.bin | cmp - r.txt && head -1 r.txt
exit=32
--- stdout
--- stderr
me: cannot read the FILE argument: No such file or directory (os error 2)
### R24
$ set -o pipefail; me sysw show 2>&1 | head -2
exit=64
--- stdout
error: the following required arguments were not provided:
  <FILE>
--- stderr
```
