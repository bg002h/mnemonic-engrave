# FIX: mnemonic-io-lib 0.1.6 — `existing`, `write_private_new`, F1 (unit U1)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. Base: me origin/master `65976930` (me#107, U0, merged at `73b7d5c0`).
Every `write.rs:N` below is a line of `crates/mnemonic-io-lib/src/write.rs` at `65976930`.
Track (architect `C/agent-reports/architect-constellation-replace-1213.md`, "Document track"): this FIX cites J8 as its spec
delta; one Opus FIX review round, a build, a classed whole-diff review.

## 0. Decided (architect 2026-12-14, C/agent-reports/architect-u1-iolib-016-1214.md)

- S1: a new crates/mnemonic-io-lib/CHANGELOG.md (§2.8) plus one me [Unreleased] Fixed line; closes [iolib-no-changelog].
- S2: skip form: a FIFO or character device is never chmodded; every other handle is, and its error refuses (§2.4); closes [io-lib-nonregular-chmod].
- S3: Exists at the check is io::Error::from(AlreadyExists); a link or create_new meeting an entry passes the OS error 17 through; temp-name exhaustion is a stated gap (§2.5).
- S4: Stream and NotWritable open in place with no create and no truncate; only a FIFO or character device is written, and any other handle is AlreadyExists with nothing written (§2.3, N19).
- S5: off Unix there is no Stream class: a directory is NotWritable, any other entry Exists; Windows is compiled, not run (§3 step 4, §8, [iolib-windows-stream-class]).
- S6: a failed temp removal after a successful link is ignored, as the directory sync is.
- S7: any lookup error other than NotFound, at any hop, is Err unchanged, ENOTDIR included (E16).
- S8: SPEC_io_lib_safe_write.md:146 and its §11 bullet are not edited in U1; FOLLOWUPS [iolib-safe-write-spec-dev-null-row].
- I2 (architect 2026-12-14, C/agent-reports/architect-u1-i2-1214.md): no printed follow-up command names a stream `--out` as a file; fixed in U1 (§2.9, rows P1-P2), not deferred.

The mid-run narrowing (coordinator 2026-12-14, after an automated security review): the F1 tolerance is limited to J8's
stream class exactly (FIFO and character device; a standard-stream alias whose handle is one of them), not "any handle that
is not a regular file"; a `metadata()` error refuses. J8 supports the narrowing: its *What exists* puts a block device with
the files ("Anything else at the name exists: a regular file, a hard link, a block device"), so only FIFOs and character
devices are streams. R12's wording ("not a regular file") is broader; this doc follows J8. Note for the record: the trial
form the review read, `f.metadata().map_or(true, |m| m.is_file())`, refuses on a `metadata()` error (`map_or(true, ..)` is
`true` on `Err`); the fail-open part was the non-regular, non-stream handles (block device, socket). Both are now pinned
(D5-D7).

## 1. Why

- **J8** (`design/SPEC_constellation_cli_uniformity.md:1752-1891`, §6j): "A file the tool writes is new unless `--replace`
  is given". *Writing*: without `--replace` by `write_private_new` ("a temporary file, then a link that cannot replace"),
  with it by `write_private`. *What exists*: "io-lib `existing` decides, the same in every tool". A stream (stdio alias,
  FIFO, character device, directly or through links) "is written into". A directory, a socket or a symbolic-link loop "is
  a write failure, exit 32". Anything else exists, including a dangling link. A file that appears between the check and
  the write "gets the same line and exit, and nothing is written".
- **R12** (architect report lines 277-360): the API (`Existing`, `existing`, `write_private_new`, link-into-place, the
  fallback, the release as 0.1.6). Where R12 and J8 differ, J8 wins (brief: "the classes ... are fixed there"): R12's
  `Exists` doc lists "a link loop"; J8 makes a loop a write failure, so a loop is `NotWritable` here.
- **F1** (architect L2, line 39): `--out /dev/null` fails in every io-lib tool, `Operation not permitted (os error 1)`,
  rc 32, because `write_direct` (`write.rs:133-137`) and `write_alias` (`write.rs:274`) `set_permissions(0o600)` on a
  device the user does not own. J8 promises that a stream is written into, so U1 fixes it (R12 "F1 fix, in both writers",
  line 343, narrowed above).
- **Not included:** me84-1 (secret M: the `nlink == 0` FIFO exemption in `fd.rs`) goes to a later io-lib release. Also not
  here: each tool's adoption and `--replace` (U2-U8), the pin moves, publishing 0.1.6 (Brian's own action).
- **Residual risk, stated (F1; narrowed by architect-iolib-foreign-fifo-1214).** After 0.1.6 a FIFO the user owns and
  any character device named as an output are written into without the mode change. A FIFO another user owns is refused
  with `EACCES` before any byte, by `write_private` and `write_private_new`, in any directory (0.1.5's chmod refused it
  with `EPERM`, except for root, which is now refused too). Still written: a character device another user owns (only
  root makes one; in a user namespace `/dev/null` belongs to the overflow uid), and a descriptor named as an alias,
  whoever owns its file. me84-1 (a reader held on an unlinked FIFO on stdout) stays open. A regular file, a block
  device and a socket keep the F-244 refusal: a chmod that fails refuses the write.

## 2. API delta (module `mnemonic_io_lib::write`; no root re-export, as today)

### 2.1 `Existing` (new)

Attributes `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` and `#[non_exhaustive]`; `pub enum Existing`. Doc texts, exact:

| item | doc comment |
|---|---|
| `Existing` | `What is at an output name, for §6j J8 of the constellation CLI uniformity spec: a file the tool writes is new unless --replace is given.` |
| `Absent` | `Nothing at the name, not even a dangling symlink.` |
| `Stream` | `A standard-stream alias of this process, a FIFO or a character device, named directly or through symlinks. It is written into and is never "existing".` |
| `NotWritable` | `A directory, a socket or a symlink loop (more than 40 links), directly or through symlinks: a write to it fails, which is the caller's I/O class.` |
| `Exists` | `Anything else: a regular file, a hard link, a block device, a symlink to one of them, or a dangling symlink.` |

Variant order as listed.

### 2.2 `existing` (new)

Signature: `pub fn existing(path: &Path) -> io::Result<Existing>`. Doc comment, exact (two paragraphs):
`Classify path without opening or writing it: the stdio-alias test of write_private, then symlink_metadata, then the last component's symlink chain, at most 40 links. Err only for a lookup error other than NotFound (EACCES on a parent directory, ENOTDIR from a link through a file), unchanged.` /
`On non-Unix there is no stdio alias and no stream or socket class: a directory is NotWritable and any other entry Exists (std reports a device such as NUL as a file).` (S5). Item names in the doc are written as intra-doc links (`` [`write_private`] ``) where they are items.

Algorithm (decided):
1. Unix: `stdio_alias_of(path)` (`write.rs:176-194`) is `Some` → `Ok(Stream)`.
2. `p = path`, `links = 0`. Loop on `fs::symlink_metadata(&p)`:
   - `Err` with kind `NotFound`: `links == 0` → `Ok(Absent)`; else `Ok(Exists)` (dangling).
   - any other `Err`: returned unchanged (S7).
   - `Ok` and a symlink: `links += 1`; `links > 40` → `Ok(NotWritable)` (a loop, J8). `fs::read_link(&p)` (`Err` returned
     unchanged); `p` = the target if absolute, else `p.parent()` joined with the target (`None` or empty parent: the target
     as is), the walk of `resolve_final` (`write.rs:306-333`). Continue.
   - `Ok`, not a symlink, by `file_type()`: regular file → `Exists`; directory → `NotWritable`; Unix (`FileTypeExt`): FIFO
     or character device → `Stream`, block device → `Exists`, socket → `NotWritable`; anything else → `Exists` (S5: off Unix std reports only file, directory and symlink, so `Stream` is Unix-only).
3. Nothing is opened: a FIFO with no reader never blocks the call.

A trailing `/` gets no special case here: `x/` with `x` absent is `Absent` (the writer then fails `Is a directory`), with
`x` a directory `NotWritable`, with `x` a regular file `Err` (`ENOTDIR`).

### 2.3 `write_private_new` (new)

Signature: `pub fn write_private_new(path: &Path, bytes: &[u8]) -> io::Result<()>`. Doc comment, exact:
`Write bytes to path as a NEW owner-only file, or into a stream; never replace anything.` /
`A standard-stream alias is written as write_private writes it. Otherwise path is classified with existing: Exists returns ErrorKind::AlreadyExists and touches nothing. Stream and NotWritable are opened in place without creating or truncating and written (a stream keeps its own mode); a directory, socket or link loop fails at that open with its OS error, and anything else found there (a regular file or a block device: the stream was replaced after the check) returns ErrorKind::AlreadyExists with nothing written. Absent: the bytes go to a sibling temp <name>.<pid>.<n>.tmp, created 0o600 and synced, which is then hard-linked to path. A link never replaces, so a file that appeared at path meanwhile gets ErrorKind::AlreadyExists and is untouched. Where the filesystem has no hard links, path is created with create_new instead and removed again if the write fails. The temp is removed in every case.` /
`A trailing / fails at the open (Is a directory) before any temp is written. Errors are the std::io::Error of the call that failed, unmodified, except the AlreadyExists of an existing name. On non-Unix there are no mode calls and no directory sync.`

Code-span rule (review I3): in every doc comment and CHANGELOG text of this unit, a code span wraps each Rust item or path (`write_private`, `write::existing`, `ErrorKind::AlreadyExists`, `create_new`), each mode (`0o600`), each flag or command (`--out`, `--replace`, `me sysw pack --out /dev/null`), each file name (`/dev/null`) and `<name>.<pid>.<n>.tmp`; OS error texts stay plain. Items in doc comments are intra-doc links where rustdoc resolves them.

Algorithm (decided):
1. Unix: `stdio_alias_of(path)` is `Some(fd)` → `write_alias(fd, bytes)` (with §2.4's rule).
2. The path ends in `/` → `write_direct(path, bytes)` (as `classify`, `write.rs:340-345`).
3. `existing(path)?` (an `Err` is returned unchanged, nothing written; S7):
   - `Exists` → `Err(io::Error::from(io::ErrorKind::AlreadyExists))` (S3). Nothing is touched.
   - `Stream` or `NotWritable` → "open in place" (S4): `OpenOptions::new().write(true)` (no `create`, no `truncate`);
     the open's error is returned; test-only `fault(Step::Swap)` runs just before the open (§2.7). The handle's
     `metadata()` (error returned): a FIFO or character device (Unix) → `write_all` with no mode call; anything else (a regular file or a block
     device: the stream was replaced after the check; off Unix, every handle) → `Err(AlreadyExists)` as S3, nothing written.
   - `Absent` → publish (4). A path with no `file_name()` (`..`-ended, empty) goes to "open in place" instead, which
     reports the OS error.
4. Publish:
   1. Unix: `sweep_dead_temps(dir, name)` (`write.rs:400-441`); `dir` is the parent (empty → `.`).
   2. `fault(Step::CreateTemp)`; create the temp exactly as `write_atomic` does (`write.rs:472-490`: `temp_name`,
      `create_new`, mode `0o600`, `n` up to 99).
   3. Unix: `fault(Step::Chmod)`; `set_permissions(0o600)` on the temp handle.
   4. `fault(Step::Write)`; `write_all`; `fault(Step::Sync)`; `sync_temp`. Drop the handle.
      Any error in 2-4 after the temp exists: remove the temp (its error ignored) and return the error unchanged.
   5. Link (test-only hooks first): `Step::Plant` writes `PLANTED` to `path`, then the link runs; `Step::Link`,
      `Step::LinkPlant` or `Step::FallbackWrite` makes the link's result `Err(io::Error::other("injected at Link"))`
      without calling it. Otherwise `fs::hard_link(&temp, path)`:
      - `Ok`: remove the temp (error ignored, S6); the directory sync as `write_atomic` (`write.rs:500-508`, with
        `fault(Step::DirSync)`, error ignored); `Ok(())`.
      - `Err` of kind `AlreadyExists`: remove the temp (ignored); return the link error unchanged (S3).
      - any other `Err`: the fallback.
   6. Fallback: `Step::LinkPlant` writes `PLANTED` to `path` first (test only). `OpenOptions::new().write(true)
      .create_new(true)` with mode `0o600` (Unix) at `path`:
      - `Err` (including `AlreadyExists`): remove the temp (ignored); return the error unchanged.
      - `Ok(f)`: Unix `set_permissions(0o600)` on `f`; `fault(Step::FallbackWrite)`; `write_all`; `sync_temp(&f)`. Any
        error: drop `f`, remove `path` (ignored), remove the temp (ignored), return the error. Success: remove the temp
        (ignored), directory sync (ignored), `Ok(())`.
5. Off Unix: steps 1 and the sweep, every mode call and the directory sync are absent; the rest is the same.

Internal structure (sharing code with `write_atomic`) is the builder's; the fault points and their order are not.

### 2.4 F1: `write_direct` and `write_alias` (changed, private) and `write_private`'s doc (changed)

Skip form (S2, decided):
- `write_direct` (`write.rs:121-142`), after the open: `fault(Step::Metadata)` then `f.metadata()?` (an error refuses,
  nothing written). FIFO or character device (Unix): no mode call, no truncate, `write_all`. Anything else: Unix
  `fault(Step::Chmod)`, `set_permissions(0o600)?`; then `set_len(0)?` if a regular file; `write_all`.
- `write_alias` (`write.rs:243-276`), after `open_for_writing`: `fault(Step::Metadata)` then `f.metadata()?`. FIFO or
  character device: no mode call. Anything else: `fault(Step::Chmod)`, `set_permissions(0o600)?`. Then `write_all`.

`write_private`'s doc (`write.rs:78-106`), two sentences replaced, exact:
- `write.rs:95`: "`0o600` is set on the handle first." → "`0o600` is set on the handle first, unless it is a FIFO or a
  character device (a pipe, a terminal, `/dev/null`), which keeps its own mode."
- `write.rs:101-103`: "A FIFO, a device, a directory or anything the library cannot classify is written directly, as
  before: open, `0o600` on the handle, truncate if a regular file, write." → "A FIFO, a device, a directory or anything
  the library cannot classify is written directly: open; a FIFO or character device is written as it is, with its own
  mode (0.1.6: `/dev/null` is written; before, the mode change failed with `Operation not permitted`); anything else gets
  `0o600` on the handle, which refuses the write if it fails, and is truncated if it is a regular file; then write."

The module header (`write.rs:1-8`): "One writing function (and `same_file`, below)." → "Two writing functions,
`write_private` (create or replace) and `write_private_new` (create only), the classifier `existing`, and `same_file`,
below." In line 3, `It is here` → `They are here`; lines 4-8 unchanged.

### 2.5 Refusals and errors (kind, Display; Linux numbers)

| case | kind | Display | raw |
|---|---|---|---|
| `Exists` at the check; the in-place handle is not a FIFO or character device (S3, S4) | `AlreadyExists` | `entity already exists` | none |
| link or fallback create meets an entry | `AlreadyExists` | `File exists (os error 17)` | 17 |
| the temp loop finds all 100 temp names `<name>.<pid>.0-99.tmp` taken (only this pid's own leftovers, which the sweep keeps) | `AlreadyExists` | `File exists (os error 17)` | 17 |
| `NotWritable` directory; a link to one; trailing `/` | `IsADirectory` | `Is a directory (os error 21)` | 21 |
| `NotWritable` socket | (uncategorized) | `No such device or address (os error 6)` | 6 |
| `NotWritable` link loop | (uncategorized) | `Too many levels of symbolic links (os error 40)` | 40 |
| `existing` on an unreadable parent | `PermissionDenied` | `Permission denied (os error 13)` | 13 |
| chmod refused on a regular file / block device (F-244 kept) | as the OS says | e.g. `Operation not permitted (os error 1)` | 1 |

The 21/6/40 values were measured with `open(O_WRONLY|O_CREAT)` on Linux; the S4 open has no `O_CREAT`, which gives the
same three errors for an existing directory, socket and loop.

The last row reads as J8's refusal at an absent name; accepted (it needs 100 leftovers of one recycled pid), not tested.

### 2.6 Version

`crates/mnemonic-io-lib/Cargo.toml:3` `0.1.5` → `0.1.6`; then `cargo update -p mnemonic-io-lib --offline` (one
`Cargo.lock` line, `Cargo.lock:613`, `0.1.5` → `0.1.6`; measured). `[dependencies]` stays empty.

### 2.7 Test-only fault steps

`enum Step` (`write.rs:51-62`, `#[cfg(test)]`) gains, after `DirSync`: `Plant`, `Link`, `LinkPlant`, `FallbackWrite`,
`Swap`, `Metadata`. Meanings: §2.3 and §2.4. `Swap` (S4): just before the "open in place", remove `path` and write
`PLANTED` there as a regular file. `fault()` (`write.rs:69-76`) is unchanged; the multi-step hooks read `FAULT`
directly.

### 2.8 Release notes (S1)

`crates/mnemonic-io-lib/CHANGELOG.md` (new), exact:
- `# Changelog`, blank, `All notable changes to mnemonic-io-lib are documented here. Earlier versions are recorded only in
  mnemonic-engrave's git history.`, blank, `## [0.1.6] - unreleased`, blank,
  `### Added`, blank,
  `- write::existing and write::Existing: what is at an output name (absent, a stream, not writable, or an existing file), for the constellation rule that a file a tool writes is new unless --replace is given.`
  `- write::write_private_new: writes a new owner-only file and never replaces one (a temp file hard-linked into place, or create_new where links are unsupported), or writes into a stream.`
  blank, `### Fixed`, blank,
  `- write_private writes into /dev/null and other character devices and FIFOs, which keep their own mode; it failed with Operation not permitted on a device the user does not own. A regular file whose mode cannot be set is still refused.`
  (code spans per §2.3's code-span rule.)
- me `crates/me-cli/CHANGELOG.md`, `[Unreleased]` `### Fixed`, appended last, exact:
  ``- **`--out /dev/null` is written** (mnemonic-io-lib 0.1.6). `me sysw pack --out /dev/null` and the converter's `--out /dev/null` exited 32 with "Operation not permitted"; they now write into the device and exit 0. A FIFO or terminal named by `--out` keeps its own mode.``

### 2.9 me: a stream `--out` in a printed follow-up command (review I2)

After F1, `me sysw pack --out /dev/null` and `me seal ... --out /dev/null` exit 0, and their follow-up lines named the device:
`re-print it with: me sysw show /dev/null` (that command exits 2, `me: not a systemwide container: TooShort(0)`) and
`load:  picotool load --verify /dev/null   (machine in BOOTSEL)`. A FIFO and `/dev/stdout` reached both lines before U1.
In `crates/me-cli/src/main.rs`, add after `fn shell_word`, exact:

```rust
/// The output named in a printed follow-up command (`re-print it with:`,
/// `load:`), asked after the write: [`shell_word`], or the placeholder for a
/// stream (`/dev/null`, a FIFO, a terminal, `/dev/stdout`), which leaves no file
/// to read back (FIX_io_lib_0_1_6 §2.9).
fn out_word(path: &std::path::Path) -> String {
    use mnemonic_engrave::io::write::{existing, Existing};
    if matches!(existing(path), Ok(Existing::Stream)) {
        SHELL_WORD_PLACEHOLDER.to_string()
    } else {
        shell_word(path)
    }
}
```

and replace `shell_word(out)` with `out_word(out)` in `run_seal_cli`'s `load:` line, and `shell_word(p)` with `out_word(p)` in
`print_pack_card`'s `Some(p)` arm. No new printed text: a stream `--out` prints `print_pack_card`'s `None` arm,
`          re-print it with: me sysw show <the file you just wrote>` (what `me sysw pack > /dev/null` prints), and
`load:  picotool load --verify <the file you just wrote>   (machine in BOOTSEL)`. A regular file, an absent name and an
`existing` error keep `shell_word`. `crates/me-cli/CHANGELOG.md`, `[Unreleased]` `### Fixed`, appended after §2.8's line, exact:
`- **A stream `--out` is no longer named as a file to read back.** After a write to `/dev/null`, a FIFO, a terminal or `/dev/stdout`, `me sysw pack`'s `re-print it with:` line and `me seal`'s `load:` line named that path, which holds no container (`me sysw show /dev/null` exits 2); they now print `<the file you just wrote>` there, as `me sysw pack` without `--out` does.`

## 3. Step order (each step one commit, trailers as the repo's)

1. **RED-1.** Add `Step::Metadata` to the test-only enum and rows D1-D7 (with child rows `D2`, `D3`, `D7` in `child()`,
   `write.rs:787-832`). Run `cargo nextest run --locked --no-fail-fast -p mnemonic-io-lib -E
   'test(/^write::tests::stream_/)'`: rc 100, 7 run, D1-D7 FAIL with the §4 RED text.
2. **GREEN-1.** §2.4 (skip form), the `write_private` doc and the me test change (§6). Same command: rc 0, 7 passed;
   then the whole workspace `cargo nextest run --locked --no-fail-fast`: rc 0.
3. **RED-2.** Rows N1-N19 and E1-E16 (with child rows `N12`, `N17` and `run_child_umask0`). The variants `Plant`,
   `Link`, `LinkPlant`, `FallbackWrite`, `Swap` come with GREEN-2, so RED-2 fails to compile. Run `cargo nextest run --locked
   --no-fail-fast -p mnemonic-io-lib -E 'test(/^write::tests::(new_|existing_)/)'`: rc 101, `could not compile
   mnemonic-io-lib (lib test)`, with `error[E0425]: cannot find function write_private_new in this scope`,
   `error[E0425]: cannot find function existing in this scope`, `error[E0433]: cannot find type Existing in this scope`,
   `error[E0599]: no variant, associated function, or constant named Plant found for enum write::Step` (and the same
   E0599 for `Link`, `LinkPlant`, `FallbackWrite`, `Swap`). Measured with one reference of each kind (wording of the machine's default toolchain, 1.97.0-nightly; on 1.85.0 E0433 reads `failed to resolve: use of undeclared type` and E0599 `no variant or associated item named`).
4. **GREEN-2.** §2.1-§2.3, §2.7, the module header. Same command: rc 0, 35 passed; then `cargo +1.85.0 check --locked --offline --tests --target x86_64-pc-windows-gnu -p mnemonic-io-lib`: rc 0 (compiles the off-Unix branches and the `all` rows; runs nothing; rc 0 on 4a07cbca, architect 2026-12-14).
5. **RED-3.** Rows P1-P2 (§4). Run `cargo nextest run --locked --no-fail-fast -p mnemonic-engrave --test cli_arg_contract -E
   'test(/for_a_stream_out_is_the_placeholder/)'`: rc 100, 2 run, 2 FAIL: P1 `left: Some("          re-print it with: me sysw
   show /dev/stdout")`, P2 `left: Some("load:  picotool load --verify /dev/stdout   (machine in BOOTSEL)")` (measured).
6. **GREEN-3.** §2.9. Same command: rc 0, 2 passed; then the whole workspace `cargo nextest run --locked --no-fail-fast`: rc 0.
7. **Release.** §2.6, §2.8 and §2.9's CHANGELOG line.
8. **Gate** (§8).

## 4. Rows (TRACE). Test functions carry these names exactly; all in `write.rs`'s `mod tests`

Helpers: `names`, `mode_of`, `run_child`, `a_dead_pid`, `OLD_CARD` as today. New helper `run_child_umask0(row, target)`:
`run_child`'s command run as `sh -c 'umask 0; exec "$0" "$@"' <exe> --exact write::tests::child --nocapture`, same env,
stdin piped, stdout and stderr piped. "Root skip": a row marked so first creates a temp file and, when its `uid()` is 0,
prints `<id> SKIP (root)` and returns. RED is on `65976930` plus the row's own test code.

F1 rows (prefix `stream_`; Unix):

| id | name | setup and call | asserts | RED on today's code |
|---|---|---|---|---|
| D1 | `stream_write_private_into_dev_null_succeeds` | root skip; `write_private("/dev/null", b"NEW\n")` | `Ok` | panic: `Err` value `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` (measured) |
| D2 | `stream_an_alias_with_fd_1_on_dev_null_is_written` | root skip; child `D2`: `write_private("/dev/stdout", b"NEW\n")`, stdout = `/dev/null` opened for writing | `child-result: Ok`, exit 0 | `child stderr: child-result: Err raw_os_error=1` (measured) |
| D3 | `stream_an_alias_on_a_regular_file_whose_chmod_fails_is_refused` | `f` = `OLD\n`; child `D3` sets `FAULT = Chmod`, calls `write_private("/dev/stdout", b"NEW\n")`, stdout = `f` opened for writing | `child-result: Err raw_os_error=none`, exit 3, `f` does not contain `NEW\n` (libtest's own header lands in `f`, so "unchanged" cannot be asserted) | `child stderr: child-result: Ok` (measured) |
| D4 | `stream_a_fifo_keeps_its_own_mode` | `mkfifo -m 644 pipe`; reader thread; `write_private(pipe, b"fifo-bytes")` | reader gets the bytes; mode still `0o644` | `left: 384` `right: 420` (measured) |
| D5 | `stream_a_direct_write_to_a_regular_file_whose_chmod_fails_is_refused` | `f` = `old`, mode 0644; `FAULT = Chmod`; `write_direct(&f, b"new")` (called directly) | `Err` Display `injected at Chmod`; `f` = `old`, mode 0644 | panic `the injected chmod must refuse: ()` (the `expect_err` message; measured) |
| D6 | `stream_a_direct_write_whose_metadata_fails_is_refused` | root skip; `FAULT = Metadata`; `write_direct("/dev/null", b"new")` | `Err` Display `injected at Metadata` | `left: "Operation not permitted (os error 1)"` `right: "injected at Metadata"` (measured) |
| D7 | `stream_an_alias_whose_metadata_fails_is_refused` | root skip; child `D7` sets `FAULT = Metadata`, `write_private("/dev/stdout", b"NEW\n")`, stdout = `/dev/null` | `child-result: Err raw_os_error=none`, exit 3 | `child stderr: child-result: Err raw_os_error=1` (measured) |

`write_private_new` rows (prefix `new_`): RED for every row is the RED-2 compile failure (§3 step 3).

| id | name | cfg | setup and call | asserts |
|---|---|---|---|---|
| N1 | `new_refuses_a_regular_file_and_leaves_it_untouched` | all | `t` = `old`, mode 0644 (Unix) | `Err` kind `AlreadyExists`, `raw_os_error()` none; `t` = `old`; mode 0644; dir = [`t`] |
| N2 | `new_refuses_a_symlink_and_leaves_the_link_and_its_target_untouched` | unix | `real` = `old`; `link` -> `real` | `AlreadyExists`; `real` = `old`; `link` a symlink with text `real`; dir = [`link`, `real`] |
| N3 | `new_refuses_a_dangling_symlink_and_creates_no_target` | unix | `link` -> `missing` | `AlreadyExists`; dir = [`link`] |
| N4 | `new_refuses_a_hard_link_and_leaves_both_names_untouched` | unix | `a` = `old`; `b` hard link | `AlreadyExists` on `b`; both `old`, same inode, `nlink` 2 |
| N5 | `new_writes_into_a_fifo` | unix | `mkfifo pipe`; reader thread | `Ok`; reader gets the bytes; dir = [`pipe`] |
| N6 | `new_writes_into_dev_null` | unix | root skip; `write_private_new("/dev/null", ..)` | `Ok` |
| N7 | `new_creates_an_absent_name_owner_only_with_no_temp_left` | all | empty dir | `Ok`; bytes; mode 0600 (Unix); dir = [`t`]; `nlink` 1 (Unix) |
| N8 | `new_a_file_planted_before_the_link_gets_already_exists_and_is_unchanged` | all | `FAULT = Plant` | `Err` kind `AlreadyExists`; `t` = `PLANTED`; dir = [`t`] |
| N9 | `new_falls_back_to_create_new_when_the_link_fails` | all | `FAULT = Link` | `Ok`; bytes; mode 0600 (Unix); dir = [`t`] |
| N10 | `new_the_fallback_refuses_a_file_planted_before_its_create` | all | `FAULT = LinkPlant` | `AlreadyExists`; `t` = `PLANTED`; dir = [`t`] |
| N11 | `new_a_fallback_failure_after_its_create_removes_the_name` | all | `FAULT = FallbackWrite` | `Err` Display `injected at FallbackWrite`; dir empty |
| N12 | `new_is_owner_only_under_umask_0` | unix | `run_child_umask0("N12", dir)`: child writes `a` with `write_private_new`, sets `FAULT = Link` and writes `b`, and `File::create`s `c` | `child-result: Ok`; `a` and `b` mode 0600; `c` 0666 (the control: umask 0 took effect) |
| N13 | `new_sweeps_a_dead_writers_temp_and_leaves_no_temp` | unix | `card.txt.<a_dead_pid()>.0.tmp` = `partial secret` | `Ok`; dir = [`card.txt`] |
| N14 | `new_a_failure_at_each_step_leaves_nothing_at_the_name` | all | for each of `CreateTemp`, `Chmod` (Unix only), `Write`, `Sync`: fresh dir, `FAULT` = it | `Err` Display `injected at <Step>`; dir empty |
| N15 | `new_a_directory_sync_failure_is_not_reported` | unix | `FAULT = DirSync` | `Ok`; bytes; dir = [`t`] |
| N16 | `new_a_trailing_slash_name_fails_before_any_temp` | unix | `dir/x/` | `raw_os_error` 21; dir empty |
| N17 | `new_writes_into_dev_stdout_as_an_alias` | unix | child `N17`: `write_private_new("/dev/stdout", b"via-dev-stdout")`, stdout piped | stdout contains `via-dev-stdout`; `child-result: Ok` |
| N18 | `new_a_directory_a_socket_and_a_link_loop_fail_with_the_open_error` | linux | a directory `d`; a `UnixListener` socket `s`; `loop` -> `loop`; `x` -> `d` | `raw_os_error` 21 (`d`, `x`), 6 (`s`), 40 (`loop`); entries unchanged; no other entry |
| N19 | `new_a_stream_replaced_by_a_file_is_refused` | unix | `mkfifo pipe`; `FAULT = Swap` | `Err` kind `AlreadyExists`, raw none; `pipe` is a regular file holding `PLANTED` |

`existing` rows (prefix `existing_`): RED for every row is the RED-2 compile failure.

| id | name | cfg | setup | asserts |
|---|---|---|---|---|
| E1 | `existing_an_absent_name_is_absent` | all | none | `Absent` |
| E2 | `existing_a_regular_file_exists` | all | `t` = `x` | `Exists`; `t` unchanged |
| E3 | `existing_a_hard_link_exists` | unix | `b` hard link of `a` | `Exists` for both |
| E4 | `existing_a_symlink_to_a_file_exists` | unix | `l` -> `t` | `Exists` |
| E5 | `existing_a_dangling_symlink_exists` | unix | `l` -> `missing` | `Exists`; `missing` not created |
| E6 | `existing_a_block_device_exists` | linux | the first `/dev` entry whose type is a block device; none: print `E6 SKIP (no block device)` and return | `Exists` |
| E7 | `existing_a_fifo_is_a_stream` | unix | `mkfifo pipe`, no reader | `Stream` (returns without blocking) |
| E8 | `existing_dev_null_is_a_stream` | unix | none | `Stream` for `/dev/null` |
| E9 | `existing_a_stdio_alias_is_a_stream` | unix | `l` -> `/dev/stdout` | `Stream` for `/dev/stdout`, `/dev/stderr`, `/dev/fd/1`, `l`, and on Linux `/proc/self/fd/1` |
| E10 | `existing_a_link_chain_to_a_stream_is_a_stream` | unix | `l1` -> `l2` -> `/dev/null`; `m` -> `pipe` (a FIFO) | `Stream` for `l1` and `m` |
| E11 | `existing_a_directory_is_not_writable` | all | a directory | `NotWritable` |
| E12 | `existing_a_link_to_a_directory_is_not_writable` | unix | `l` -> a directory | `NotWritable` |
| E13 | `existing_a_socket_is_not_writable` | unix | `UnixListener::bind(s)` | `NotWritable` |
| E14 | `existing_a_link_loop_is_not_writable` | unix | `loop` -> `loop`; `a` -> `b` -> `a` | `NotWritable` for `loop` and `a` |
| E15 | `existing_an_unreadable_parent_is_an_error` | unix | `d` mode 0o000 holding `x`; if `x` is still readable, restore 0o700 and panic `precondition: the directory is still readable (running as root?)` (as S10, `write.rs:1956`) | `Err` kind `PermissionDenied`; restore 0o700 |
| E16 | `existing_a_link_through_a_regular_file_is_an_error` | unix | `f` regular; `l` -> `f/x` | `Err` with `raw_os_error` 20 (`ENOTDIR`) (S7) |

Counts: 7 D + 19 N + 16 E = 42 new rows; io-lib 70 tests today → 112. Workspace today 1171 passed, 2 skipped → 1213
passed, 2 skipped (measured base; the new count is arithmetic).

me rows (prefix `bh_me_i11_`), in `crates/me-cli/tests/cli_arg_contract.rs` after `bh_me_i11_printed_picotool_path_is_one_shell_word`,
using that file's `setup`, `me`, `code`, `err`, `seal_load_line`, `MD1`, `MD1B`, `MD1C`. Measured form: C/agent-reports/architect-u1-i2-1214.md.

| id | name | setup and call | asserts | RED on GREEN-2 and on `65976930` |
|---|---|---|---|---|
| P1 | `bh_me_i11_printed_show_command_for_a_stream_out_is_the_placeholder` | `setup()`; for `out` in `/dev/stdout`, `/dev/null` (that order): `sysw pack --no-passphrase --out <out> text:6162` | exit 0; stderr's last line is `          re-print it with: me sysw show <the file you just wrote>` | `left: Some("          re-print it with: me sysw show /dev/stdout")` (measured) |
| P2 | `bh_me_i11_printed_picotool_line_for_a_stream_out_is_the_placeholder` | `setup()`; for `out` as P1: `seal --plaintext MD1 --plaintext MD1B --plaintext MD1C --out <out>` | exit 0; the first line starting `load:` equals `seal_load_line("<the file you just wrote>")` | `left: Some("load:  picotool load --verify /dev/stdout   (machine in BOOTSEL)")` (measured) |

Counts with P1-P2: 44 gate rows (42 io-lib + 2 me); workspace 1215 passed, 2 skipped (measured on GREEN-2 + §6 + §2.9 + P1-P2).

## 5. Coverage (spec or R12 sentence → rows)

| sentence | rows |
|---|---|
| J8 *Writing*: without `--replace` by `write_private_new` (a temporary file, then a link that cannot replace); written 0600 | N7, N9, N12, N13 |
| J8 *Writing*: "A failure leaves an existing file untouched." | N1-N4, N8, N10, N14 |
| J8 *What exists*: a stream (alias, FIFO, character device, through links) is written into | E7-E10, N5, N6, N17, D1, D2 |
| J8: a directory, a socket or a link loop is a write failure | E11-E14, N18, N16 |
| J8: anything else exists: regular file, hard link, block device, link to one, dangling link | E2-E6, N1-N4 |
| J8 *Refusal*: a file that appears between the check and the write: same line, nothing written | N8, N10, N19 |
| R12: `existing` `Err` only for a lookup error other than NotFound | E15, E16, E1 |
| R12 4.5 link `AlreadyExists` removes the temp; 5 fallback, its `AlreadyExists`, its cleanup | N8, N9, N10, N11 |
| R12 4: sweep, temp 0600, umask-proof | N12, N13 |
| R12 F1 (narrowed): a stream is written, a regular file's chmod failure still refuses, a metadata error refuses | D1-D7 |

## 6. Tests that change

Measured by applying the F1 fix to `65976930` and running the whole workspace (rc 100: 2 failures, one my own trial row):
- `crates/me-cli/tests/sysw_cli.rs:2927` `pack_does_not_print_a_digest_for_a_write_that_failed` uses `--out /dev/null` as
  "the cheapest reproducible failing write" (`:2928-2936`); under F1 that write succeeds. Change: a directory instead.
  `let held = tempfile::tempdir().unwrap();`, `--out` = `held.path()`; the comment becomes "A directory: the open fails
  `Is a directory`, which is the cheapest reproducible failing write there is (io-lib 0.1.6 writes into /dev/null)."; the
  first assertion becomes `assert_eq!(out.status.code(), Some(32), "the write to a directory must fail")` (as `cargo fmt` lays it out). Measured: PASS
  under the F1 fix (rc 0); today's binary gives rc 32, `me: cannot write the output: the --out file: Is a directory (os
  error 21)` for that command.
- No io-lib row changes. No other me row pins the old behaviour: `seal_cli.rs:317` and `:332` pass `--out /dev/null` to
  commands refused before the write; `history_purge.rs`, `terminal_destination.rs`, `world_readable_output.rs` use
  `/dev/null` as `script`'s log or as stdout, not as `--out`.
- Comments in `me-cli/src/main.rs:3977` and `:4218` ("Measured on `--out /dev/null` ...") are history of F-605 and stay. After U1 a successful pack to `/dev/null` prints its card; §2.9 keeps that card from naming `/dev/null`. No existing me row pins a stream in a follow-up line (whole workspace with §2.9: rc 0).

## 7. Callers (origin default heads fetched 2026-12-14)

| repo | io-lib in `Cargo.lock` | uses from `write` | 0.1.6 breaks its build before its unit? |
|---|---|---|---|
| me `65976930` | path dep (`me-cli/Cargo.toml:28`), lock 0.1.5 | `write_private`, `same_file`, `Endpoint` (`main.rs:3168`, via `mnemonic_engrave::io`) | No: additive; gets 0.1.6 and F1 in this unit (the §6 test) |
| ms `976f54b` | 0.1.3 | `write_private` (`out.rs:278`), `same_file` | No: lock pins 0.1.3 until U-ms |
| md `8c325bd8` | 0.1.3, `vendor/` | `write_private` (`cmd/mod.rs:139`), `same_file`, `Endpoint` | No. Its unit must add `write::write_private_new`, `write::existing`, `write::Existing` to `crates/md-cli/tests/cli_p3_decline.rs:102-106`'s adopted list |
| mk `652cf47` | 0.1.3, `vendor/` | `write_private` (`cmd/encode.rs:583`), `same_file` | No |
| mt `16c01b5` | 0.1.5 | `write_private` (`cli.rs:1608`), `same_file` | No |
| tk `71acdbe8` | 0.1.5, `vendor/` | `write_private` (7 sites, e.g. `cmd/seed_xor.rs:511`) | No. Its unit (U6) must lift the decline in `crates/mnemonic-toolkit/tests/p3_declined_crate_items.rs:58-62` ("a longer name such as `write_private_new` is still an offender") |
| mnemonic-gui `41b4f9f` | 0.1.5 (through tk) | none directly | No (U9, through the tk tag) |
| mr `15cf45577`, rw `9397132f` | none | none (rw has its own `saveload::file::write_private`) | No |

No caller glob-imports `write::*`, so the new names collide with nothing. `Existing` is `#[non_exhaustive]`: a caller's
match needs a wildcard arm.

## 8. Build gate and review class

Gate, from any directory, cargo env per `C/briefs/cargo-env-standard-1124.md`:
`bash /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/build-gate.sh <worktree> origin/master --rows
'(package(mnemonic-io-lib) & test(/^write::tests::(new_|existing_|stream_)/)) | (package(mnemonic-engrave) & test(/_for_a_stream_out_is_the_placeholder$/))' --rows-expect 44`
On `65976930` this exits 1 at preflight, `FAIL preflight rows: 0 tests match` (run). After
GREEN-3 every step must PASS (the mutation row prints `SKIP mutation (paused until 2099-12-31 ...)` while status/mutation-paused-until holds, which does not fail the gate). The me section is partial (no `receipt = full`: go-build, shellcheck and the release builds are left out), so the build gate is this local run plus green CI on the pushed head.

Review class (`C/scripts/review-class.sh <worktree> origin/master` on a local trial commit of this unit's files): B
(`Cargo.lock`) + C (`write.rs`) + D (tests, CHANGELOGs, `Cargo.toml`): "s1 Opus design/threat slice with executed probes;
s2 Sonnet tests-can-fail against mutation-gate survivors". The architect adds Opus s1 for J8. Not machine-covered: Windows at run time (io-lib's tests never run there; §3 step 4 compiles them for
x86_64-pc-windows-gnu; first runtime evidence is md's Windows leg in U3; `--out NUL` is refused, FOLLOWUPS
`[iolib-windows-stream-class]`), macOS error numbers (N18 is
Linux-only), the block-device and root branches (no root, no owned block device).

## 9. Proposed FOLLOWUPS lines (listed, not appended)

- [iolib-safe-write-spec-dev-null-row] status=open grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/author-fix-iolib-016-1214.md repo=me :: SPEC_io_lib_safe_write.md:146 and its §11 /dev/null bullet say /dev/null refuses with EPERM; io-lib 0.1.6 writes it with its mode unchanged (FIX_io_lib_0_1_6 S2/S8).
- [iolib-safe-write-gate-stale] status=open grade=N kind=tooling owner=none filed=2026-12-14 src=coordinator/agent-reports/author-fix-iolib-016-1214.md repo=me :: scripts/io-lib-safe-write-gate.sh plan exits 1 on 65976930 (spec rows W37-W39 vs the code's W36-W38 ids; 2 quotes missing); not CI, but a committed gate that no longer passes.
- [iolib-016-adopters-decline-lists] status=open grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/author-fix-iolib-016-1214.md :: md tests/cli_p3_decline.rs:101-105 and tk tests/p3_declined_crate_items.rs:58-62 go red when U3 and U6 adopt write_private_new/existing; each unit extends its adopted list.
- [iolib-windows-stream-class] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-u1-iolib-016-1214.md repo=me :: io-lib 0.1.6 existing has no stream class off Unix: std's Windows FileType counts NUL, CON and named pipes as files, so --out NUL is refused (Exists) or fails (a metadata error) instead of being written as J8 writes /dev/null; io-lib's own tests never run on Windows (release.yml builds me there, runs nothing).

`[io-lib-nonregular-chmod]` closes with U1's GREEN-1 commit (a new line with
`status=closed@<sha>`, direct-pushed after merge).

## 10. Commands the author ran (rc)

All on `/scratch/cache/fix-iolib-016-1214/wt` at `65976930`, trial edits reverted before this commit:
- `cargo nextest run --locked --no-fail-fast` (base): rc 0, 1171 passed, 2 skipped.
- RED-1 exactly as §3 step 1 (D1-D7 and `Step::Metadata` on `65976930`): rc 100, 7 run, 7 FAIL with the §4 texts.
- GREEN-1 trial (§2.4 skip form, narrowed to FIFO and character device, plus the §6 me change), full workspace: rc 0,
  1178 passed, 2 skipped.
- F1 (R12 form) + full workspace, earlier: rc 100, 2 failures (the §6 row; my own D3 draft, corrected).
- Compile probe for new items: rc 101, the four errors in §3 step 3.
- me row rewritten, `-p mnemonic-engrave --test sysw_cli -E 'test(=pack_does_not_print_a_digest_for_a_write_that_failed)'`: rc 0.
- Version bump + `cargo update -p mnemonic-io-lib --offline`: rc 0, one lock line.
- `review-class.sh` on a local trial commit: rc 0 (B+C+D).
- §8's `build-gate.sh` command as printed (`--rows-expect 42`): rc 1, `FAIL preflight rows: 0 tests match`.
- rustc probe of S3's two error values: as §2.5.
