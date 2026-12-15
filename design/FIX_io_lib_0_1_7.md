# FIX: mnemonic-io-lib 0.1.7 — stream readers: this user's FIFO by mode, another user's character device

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. Base: me origin/master `b69d41e5` (io-lib 0.1.6).
Every `write.rs:N` below is a line of `crates/mnemonic-io-lib/src/write.rs` at `b69d41e5`.
Ruling: `C/agent-reports/architect-iolib-017-1214.md` (architect, Opus 5.5, 2026-12-14; C = the coordinator repo).
Track (ruling Q4): small-fix. One FIX review round, a build, a classed whole-diff review.

## 0. Decided (ruling Q1-Q4) and open

- Q1: both writers refuse, before any byte and before any mode call, by `refuse_shared_stream(&f.metadata()?, euid())` on the
  open handle; the path is never inspected (§2.1).
- Q2: the texts and exits of §2.5; no CLI code changes.
- Q3: rows G0-G10 (§4; G5c and G10 added at review r1), plants P1-P8 (§4.3; P9 added here, P10 and P11 at review r1), the rows that change (§6).
- Q4: version 0.1.7, the io-lib CHANGELOG `### Security` entry, the spec edits of §2.8, verbatim; CLI re-pin units U2-U8 pin
  0.1.7 instead of 0.1.6 (§7); the tag `mnemonic-io-lib-v0.1.7`; publishing is Brian's action.
- Prior rulings changed (ruling Q1, "Prior rulings changed"): architect-iolib-foreign-fifo-1214 Q1's "The holder's own `mkfifo`
  is theirs" now holds for an owner-only FIFO only; its "Character devices are left out. Only root can make one" is replaced
  by rule 3 of §2.1. J8's `--replace` rule is unchanged.
- **OPEN-1 (ruled by the coordinator, 2026-12-14):** the me [Unreleased] Fixed line is the author's recommendation, verbatim in §2.7.
- **OPEN-2 (ruled by the coordinator, 2026-12-14):** [iolib-safe-write-spec-dev-null-row] stays open in 0.1.7: its §11 half
  (SPEC_io_lib_safe_write.md:332-333) has no ruled text. This FIX edits :146 only and lists no closing line.
- **Not included** (ruling "Open questions"): whether `mr` adopts rules 2 and 3 for heir_plan (FOLLOWUPS
  `[mr-heir-stream-rule]`); a planted link to a regular file of the holder's under `--replace` (FOLLOWUPS
  `[iolib-planted-link-regular-file]`, triage owed). Also not here: each CLI's re-pin (U2-U8), publishing 0.1.7.

## 1. Why

Two secret findings, both grade I, both confirmed RED on `b69d41e5` (ruling Q3):

- `fixiolibfifo-r1-own-fifo-via-planted-link` (me FOLLOWUPS `[iolib-own-fifo-planted-link]`): the holder's own FIFO made with
  `mkfifo` under umask 022 is 0644. Another user who plants a symlink to it at the output name, in a final component (G3a,
  G3b) or as a directory link in an intermediate component (G4a, G4b), and reads it, gets the bytes: 0.1.6 writes any FIFO
  this user owns (`write.rs:413-416` tests only `st_uid`).
- `iolib-foreign-chardev-tty` (me FOLLOWUPS `[iolib-foreign-chardev-tty]`): any user who opens `/dev/ptmx` owns the
  terminal it gets and can make it 0666. A symlink to it planted at the output name (G5a, G5b), or the terminal named
  directly (G6), is written and its owner reads the bytes from the master side. 0.1.6 exempts every character device
  (`write.rs:408-410`: "only root makes one", which is false). G7: in a user namespace `/dev/zero` is the overflow uid's
  and is written.

The 0.1.6 doc comments that 0.1.7 replaces: `write.rs:117-118`, `:120`, `:141`, `:207`, `:209`, `:234`, `:404-411`.

## 2. Code delta (module `mnemonic_io_lib::write`; no API change)

Appendix A is the GREEN diff (`green.diff`, sha256 `e02883d1...`, the architect's with rows G5c and G10 and the G8 skip added at review r1, run on `b69d41e5`). Where this doc and
Appendix A differ, **this doc wins**; Appendix A has no module-header text, no version, no CHANGELOG and no spec edits (all
in §2.6-§2.8), and its test hunks are split between the RED and GREEN commits as §3 says.

### 2.1 The rule (ruling Q1)

`refuse_foreign_fifo` (`write.rs:412-420`, private, `#[cfg(unix)]`) is renamed `refuse_shared_stream`, same signature
`fn refuse_shared_stream(m: &fs::Metadata, euid: u32) -> io::Result<()>`. In order:
1. FIFO and `m.uid() != euid` → `Err(io::Error::from_raw_os_error(13))` (unchanged from 0.1.6).
2. FIFO, `m.uid() == euid`, and `(m.mode() & 0o777) & 0o077 != 0` → `Err(io::Error::new(io::ErrorKind::PermissionDenied,
   format!("a FIFO other users could have opened (mode {mode:03o}): use a new FIFO made with mkfifo -m 600")))` where
   `mode = m.mode() & 0o777`.
3. Character device, `m.uid() != euid`, `m.uid() != 0`, and not `is_dev_null(m)` → `Err(io::Error::from_raw_os_error(13))`.
4. Anything else → `Ok(())`.

New private helper `is_dev_null(m: &fs::Metadata) -> bool` (`#[cfg(unix)]`): `fs::metadata("/dev/null")` is `Ok`, is a
character device, and its `rdev()` equals `m.rdev()`; a lookup error is `false`.

The two call sites, `write.rs:248` (`open_in_place`, the `write_private_new` path) and `write.rs:385` (`write_direct`, the
`write_private` path), call `refuse_shared_stream(&m, euid())?` where they called `refuse_foreign_fifo`, still after
`f.metadata()?` and before `f.write_all`. `write_alias` (descriptors: `/dev/stdout`, `/dev/fd/N`, `/proc/self/fd/N`) is
unchanged and asks nothing. The test-only `swap_after_open` and `fault` hooks are unchanged.

What this does not close is stated in §9 (three secret M residuals) and in the doc comment of §2.4.

### 2.2 Platforms

Linux: every row runs. FreeBSD and Windows: `cargo clippy --lib -D warnings` for `x86_64-unknown-freebsd` and
`x86_64-pc-windows-gnu` rc 0 (architect; `--all-targets` errors identical to base). macOS: not checked. The rule uses only
POSIX `st_uid`, `st_mode`, `st_rdev`.

### 2.3 Doc comments (exact; GREEN lines as in Appendix A)

- `write_private`, `write.rs:117-118` (two lines) are replaced by: "Before any byte is written, a stream another user could
  read from is refused, whatever path or symlink reached it (Unix; asked of the open handle): a FIFO another user owns, and a
  character device neither this user nor root owns other than `/dev/null` (a terminal another user opened), with
  `Permission denied` (EACCES); this user's FIFO whose mode gives group or other any bit, with `PermissionDenied` and the text
  "a FIFO other users could have opened (mode NNN): use a new FIFO made with mkfifo -m 600"." `write.rs:120`'s "except the
  EACCES of another user's FIFO." becomes "except those refusals."
- `Existing::Stream`, `write.rs:141`: "(except a FIFO another user owns, which the writers refuse)" becomes "(except a stream
  another user could read, which the writers refuse)".
- `write_private_new`, `write.rs:207`: "a FIFO another user owns is refused as [`write_private`] refuses it" becomes "a stream
  another user could read is refused as [`write_private`] refuses it"; `write.rs:209`: "and the EACCES of another user's FIFO"
  becomes "and the refusals of [`write_private`]".
- `open_in_place`, `write.rs:234`: [`refuse_foreign_fifo`] becomes [`refuse_shared_stream`].
- `refuse_shared_stream`, `write.rs:404-411` replaced by Appendix A's 18 doc lines ("Refuse a stream opened by name whose
  bytes another user could read, asked of the open handle (`fstat`), never of the name, ..."; its third bullet replaces the
  false "only root makes one" with "Any user who opens `/dev/ptmx` owns the terminal it gets, and can make it writable to
  all, so another user's terminal reads back what is written; `/dev/null` is exempt because in a user namespace it belongs
  to the overflow uid.").
- **Module header (not in Appendix A).** After `write.rs:23` (the `//!` line after "be the first place a caller could weaken
  the mode by accident."), insert these four lines, so a `//!` line still precedes `//! ## Is this output one of my inputs`:

  `//! A FIFO it writes into by name is held to the same rule: one whose mode gives` /
  `//! group or other any bit is refused, since a reader it already let in cannot be` /
  `//! shut out.` /
  `//!`

### 2.4 What stays written, and the residuals (for the reviewer; no code)

Written: this user's FIFO with no group or other bit (G0, W9, D4, N5), a character device this user owns (G9) or root owns
(G8; outside a user namespace; inside one (toolbox, distrobox) a host device shows the overflow uid and is refused EACCES, except `/dev/null` (G7)), `/dev/null` whoever owns it (F5), a descriptor (F6). The residuals (ruling Q1, §9 lines): (a) a reader who opened a
FIFO while its mode allowed it keeps it after a chmod, so the text says "a new FIFO", not chmod; (b) macOS/FreeBSD
extended (NFSv4) ACLs grant read with no mode bit (Linux POSIX ACLs show in the group bits: `setfacl -m u:nobody:r` on a
0600 FIFO gives `stat %a` 640, architect); (c) a planted link can still steer the write to a stream the rule allows.

### 2.5 Refusals and exits (holder-visible)

| case | kind | `Display` (exact) | raw |
|---|---|---|---|
| FIFO another user owns (unchanged) | `PermissionDenied` | `Permission denied (os error 13)` | 13 |
| this user's FIFO, `mode & 0o077 != 0` | `PermissionDenied` | `a FIFO other users could have opened (mode NNN): use a new FIFO made with mkfifo -m 600` | none |
| character device, owner neither euid nor 0, not `/dev/null` by `rdev` | `PermissionDenied` | `Permission denied (os error 13)` | 13 |

`NNN` is `format!("{:03o}", mode & 0o777)` (e.g. `644`, `620`, `604`). Nothing reaches the stream in any row.

me, measured (architect, GREEN tree, `me sysw pack --no-passphrase --out p text:6869`; and this author, §6's trial, the
`bughunt_me_01b` row on a umask-022 FIFO): a 0644 FIFO gives exactly
`me: cannot write the output: the --out file: a FIFO other users could have opened (mode 644): use a new FIFO made with mkfifo -m 600`
and exit 32, the reader gets 0 bytes; a `mkfifo -m 600` FIFO: exit 0, the reader gets 61 bytes. Another user's terminal (measured, reviewer, GREEN me in a user
namespace, directly and through uid 1's link): `me: cannot write the output: the --out file: Permission denied (os error 13)`, exit 32 (the line
is `write_out`'s, `crates/me-cli/src/main.rs:3270-3290`: `{e}`, then a state tail only for a regular file or an absent name).

Other CLIs (not run; they pin 0.1.3 or 0.1.5 until their re-pin unit, §7): each prints the same `{e}` inside its existing
write-failure line with its existing IO exit; no CLI code changes. The toolkit manual needs no change (ruling Q4: no page
under `docs/manual/src/40-cli-reference/` quotes a changed text).

### 2.6 Version

`crates/mnemonic-io-lib/Cargo.toml:3` `0.1.6` → `0.1.7`; then `cargo update -p mnemonic-io-lib --offline` (one
`Cargo.lock` line, `Cargo.lock:613`, `0.1.6` → `0.1.7`; measured). `[dependencies]` stays empty.

### 2.7 Release notes

`crates/mnemonic-io-lib/CHANGELOG.md`: insert above `## [0.1.6] - 2026-12-14` (line 5), exact, each element separated by one
blank line: `## [0.1.7] - unreleased`, `### Security`, and the bullet

``- `write_private` and `write_private_new` refuse, before any byte, this user's FIFO whose mode gives group or other any bit, and a character device neither this user nor root owns other than `/dev/null` (another user's terminal); the test is on the open handle, so symlinks in the path and a swap after the open do not matter.``

followed by one blank line before `## [0.1.6]`. (`unreleased` as 0.1.6's FIX had it; the release commit sets the date.)

me `crates/me-cli/CHANGELOG.md`, `[Unreleased]` `### Fixed`, appended last (after the `**A stream `--out` is no longer named as a file to read back.**` bullet), exactly:

``- **A FIFO or terminal another user could read is not written** (mnemonic-io-lib 0.1.7). An `--out` that names this user's FIFO whose mode gives group or other any bit exits 32 with `me: cannot write the output: the --out file: a FIFO other users could have opened (mode NNN): use a new FIFO made with mkfifo -m 600`; a terminal another user owns, named directly or through a symlink, exits 32 with `Permission denied (os error 13)`. Nothing is written. A FIFO made with `mkfifo -m 600` is written as before.``

### 2.8 Spec edits (ruling Q4; in this PR; lockstep text, not a spec round)

`design/SPEC_io_lib_safe_write.md`:
- `:145`, the FIFO row, becomes exactly:
  `| FIFO | DIRECT | written through when this user owns it and its mode gives group and other no bit; another user's FIFO: Permission denied (os error 13); this user's FIFO with a group or other bit: the 0.1.7 text; nothing written (0.1.7) |`
- `:146`, the char-device row, becomes exactly:
  ``| char device (`/dev/null`, a tty) | DIRECT | written (`/dev/null` included, 0.1.6); a device neither this user nor root owns, other than `/dev/null`: Permission denied (os error 13), nothing written (0.1.7) |``
- `:238`, row W9: its setup cell's `` `mkfifo` `` becomes `` `mkfifo -m 600` ``; the rest of the row is unchanged.

`design/SPEC_constellation_cli_uniformity.md`:
- `:1771-1774` (4 lines) become these 7 lines (two-space indent, wrapped at 78 columns; the first and last words are the
  unchanged neighbours "refuses a stream name keeps that refusal." and "A descriptor"):

  `  refuses a stream name keeps that refusal. A stream another user could read` /
  `  is not written: a FIFO named by path that another user owns, this user's` /
  `  FIFO whose mode gives group or other any bit, and a character device neither` /
  ``  this user nor root owns other than `/dev/null` (another user's terminal),`` /
  `  named directly or through symbolic links, because whoever reads it would get` /
  `  the output: io-lib refuses each before any byte, a write failure (exit 32),` /
  ``  and `mr` keeps its refusal of another user's file. A descriptor``
- `:1872-1873` (the printed ms FIFO test; after the edit above they are `:1875-1876`): `` `mkfifo f; cat f `` at the end of
  :1872 becomes `` `mkfifo -m 600 f; ``, and :1873's leading `  > got.txt` becomes `  cat f > got.txt`. The two lines are then
  exactly:

  ``  output: /dev/null: Operation not permitted (os error 1)`); `mkfifo -m 600 f;`` /
  ``  cat f > got.txt & ms encode --phrase - --out f < p.txt; wait; grep -c '^ms1'``

  Run as printed on today's ms 0.24.0 (`mkfifo -m 600 f; cat f > got.txt & ms encode --phrase - --out f < p.txt; wait;
  grep -c '^ms1' got.txt`, `p.txt` the all-zero phrase): prints `1`, rc 0, `f` mode 600 (measured). "(passes today)" stays.

## 3. Step order (each step one commit; trailers as the repo's)

Setup: save Appendix A to a file, `awk '/^```diff$/{f=1;next} /^```$/{f=0} f' design/FIX_io_lib_0_1_7.md > green.diff`;
`sha256sum green.diff` must start `e02883d1`. Env: `MNEMONIC_IO_LIB_REQUIRE_USERNS=1` for every run below (a host with no
user namespace then fails the namespace rows instead of skipping them).

1. **RED.** `{ sed -n 13,16p green.diff; sed -n 150,168p green.diff; sed -n 270,615p green.diff; } > red.patch;
   git apply red.patch` (the child arm `"G7"`, the `msg={e}` print, and the G block: `shared_fifo_text`, `mkfifo_mode`,
   `refused_any`, `PLANT_LINK`, `PLANT_DIRLINK`, `run_plant`, `PLANT_TTY`, `PTY_PY`, `planted_tty`, rows G0-G10, with G5c). Nothing
   else. Run `cargo nextest run --locked --no-fail-fast -p mnemonic-io-lib -E 'test(/^write::tests::g[0-9]/)'`: rc 100,
   `15 tests run: 4 passed, 11 failed, 122 skipped`; G0, G8, G9, G10 pass; the 11 others FAIL with §4's RED text.
2. **GREEN.** `git checkout b69d41e5 -- crates/mnemonic-io-lib/src/write.rs crates/me-cli/tests/bughunt.rs && git apply
   green.diff` (the RED hunks come back unchanged; this adds the fix, the doc comments and §6's row changes), then the module
   header of §2.3. Same command: rc 0, `15 tests run: 15 passed`. Then the whole workspace `cargo nextest run --locked
   --no-fail-fast`: rc 0, `1240 tests run: 1240 passed, 2 skipped` (base `b69d41e5`: 1225 run; +15 G rows; measured in the §8 gate).
3. **Release.** §2.6, §2.7 (io-lib CHANGELOG and the me line).
4. **Texts.** §2.8.
5. **Gate** (§8).

## 4. Rows (TRACE). Test functions carry these names exactly; all in `write.rs`'s `mod tests`

Helpers, existing: `fifo_reader`, `mode_of`, `root_skip`, `in_userns`, the `child` dispatcher (`"F2"` = `write_private_new`
of `MNEMONIC_IO_LIB_TARGET`, `"F3"` = `write_private` of it). New, in Appendix A: `shared_fifo_text(mode)` (the §2.5 text),
`mkfifo_mode(p, mode)`, `refused_any(se, got)` (the reader got `""` and the child printed `child-result: Err`), `run_plant`,
`planted_tty`, the scripts `PLANT_LINK` (uid 1 plants `d/card.bin` -> the holder's `mkfifo -m 644` FIFO in a 0777 `d`, and
reads it), `PLANT_DIRLINK` (uid 1 plants `d/sub` -> the holder's directory `h` holding a 0644 FIFO `card.bin`; the holder
writes `d/sub/card.bin`), `PLANT_TTY` (uid 1 runs `PTY_PY`: `pty.openpty()`, chmod 0666 on the slave, a link
`d/card.bin` -> it, reads the master; `$3` = `link` writes `d/card.bin`, `ownlink` the holder's own link `$1/own.bin` to the slave, `direct` the slave's name). RED is on `b69d41e5` plus
§3 step 1, measured (`C/agent-reports/author-fix-iolib-017-1214.md`; the architect's `red-final.log` agrees).

### 4.1 RED rows (fail on `b69d41e5`)

| id | name | cfg | asserts | RED on `b69d41e5` | killed by |
|---|---|---|---|---|---|
| G1 | `g1_new_refuses_its_own_fifo_that_others_could_open` | unix | `mkfifo -m 644`, reader; `write_private_new`: reader got `""`; `Err` kind `PermissionDenied`, `raw_os_error()` none, `Display` = `shared_fifo_text(0o644)` | `a reader got the bytes` `left: "fifo-bytes"` | P1, P8 |
| G2 | `g2_replace_refuses_its_own_fifo_that_others_could_open` | unix | `mkfifo -m 620`, reader; `write_private`: reader got `""`; `PermissionDenied`; `Display` = `shared_fifo_text(0o620)` | `a reader got the bytes` `left: "fifo-bytes"` | P1, P7 |
| G3a | `g3a_new_refuses_a_planted_link_to_the_holders_own_fifo` | linux | `run_plant("F2", PLANT_LINK, "0777")`; `refused_any`; stderr contains `shared_fifo_text(0o644)` | `a reader got the bytes: child-result: Ok` `left: "SECRET-BYTES"` | P1, P8 |
| G3b | `g3b_replace_refuses_a_planted_link_to_the_holders_own_fifo` | linux | as G3a with `"F3"` | as G3a | P1 |
| G4a | `g4a_new_refuses_a_planted_directory_link_to_the_holders_own_fifo` | linux | `run_plant("F2", PLANT_DIRLINK, "0777")`; as G3a | as G3a | P1, P8 |
| G4b | `g4b_replace_refuses_a_planted_directory_link_to_the_holders_own_fifo` | linux | as G4a with `"F3"` | as G3a | P1 |
| G5a | `g5a_new_refuses_a_planted_link_to_another_users_tty` | linux | `planted_tty("F2", "link")`; stderr contains `tty-uid=1 `; `refused_any`; stderr contains `child-result: Err raw_os_error=13` | `a reader got the bytes: tty-uid=1 mode=666` ... `left: "SECRET-BYTES"` | P2, P8 |
| G5b | `g5b_replace_refuses_a_planted_link_to_another_users_tty` | linux | as G5a with `"F3"` | as G5a | P2 |
| G5c | `g5c_another_users_tty_through_the_holders_own_link_is_refused` | linux | `planted_tty("F2", "ownlink")` (the holder links `$1/own.bin` -> uid 1's slave); as G5a | as G5a | P2, P8, P10 |
| G6 | `g6_another_users_tty_named_directly_is_refused` | linux | `planted_tty("F3", "direct")`; as G5a | as G5a | P2 |
| G7 | `g7_a_device_another_user_owns_is_refused` | linux | in a namespace, child `"G7"` writes `/dev/zero` with `write_private_new` then `write_private`; stderr lacks `devzero-uid=0\n`; contains `child-result: Err raw_os_error=13` | `child stderr: devzero-uid=65534` / `child-result: Ok` | P2 |

### 4.2 Guard rows (pass on `b69d41e5`; each must stay GREEN)

| id | name | cfg | asserts | killed by |
|---|---|---|---|---|
| G0 | `g0_its_own_owner_only_fifo_is_written` | unix | `mkfifo -m 700`; `write_private_new` then `write_private`, a reader each: bytes received; mode still `0o700` | P9 |
| G8 | `g8_a_device_root_owns_is_written` | unix | root skip; `write_private_new` and `write_private` of `/dev/zero`: `Ok` | P4 |
| G9 | `g9_its_own_tty_is_written` | linux | `PTY_PY` run as this user (no namespace); `write_private_new(<slave>, b"PTY-BYTES")`; the master read `PTY-BYTES` | P3 |
| G10 | `g10_dev_null_through_a_link_is_written_whoever_owns_it` | linux | in a namespace a link `$1/n` -> `/dev/null` (uid 65534); F2 then F3: `child-result: Ok` | P5, P11 |

### 4.3 Plants (each on the GREEN `write.rs`, one `perl -0pi -e` edit, the io-lib suite, then restored)

| plant | edit (perl substitution on GREEN `write.rs`) | rows red (measured) |
|---|---|---|
| P1 no mode clause | `s/if mode & 0o077 != 0 \{/if false \&\& mode \& 0o077 != 0 {/` | 7: G1 G2 G3a G3b G4a G4b F7 |
| P2 no device clause | `s/\} else if t.is_char_device\(\) && m.uid\(\) != euid/} else if false \&\& t.is_char_device() \&\& m.uid() != euid/` | 5: G5a G5b G5c G6 G7 |
| P3 own device refused | `s/t.is_char_device\(\) && m.uid\(\) != euid && /t.is_char_device() \&\& /` | 1: G9 |
| P4 root device refused | `s/ && m.uid\(\) != 0 && !is_dev_null/ \&\& !is_dev_null/` | 2: G8 F7 |
| P5 no `/dev/null` exemption | `s/ && !is_dev_null\(m\) \{/ {/` | 2: F5 G10 |
| P6 asks the path | `s/^        refuse_shared_stream\(&m, euid\(\)\)\?;/        refuse_shared_stream(\&fs::metadata(path)?, euid())?;/mg` | 2: F10 F11 |
| P7 mask 0o044 | `s/if mode & 0o077 != 0 \{/if mode \& 0o044 != 0 {/` | 1: G2 |
| P8 write before check (new writer) | `s/(\n\s*#\[cfg\(unix\)\]\n\s*refuse_shared_stream\(&m, euid\(\)\)\?;\n)(\s*)f\.write_all\(bytes\)\n/\n$2f.write_all(bytes)?;$1$2Ok(())\n/` | 9: G1 G3a G4a G5a G5c F8 F2 F1 F10 |
| P9 mask 0o777 (an owner-only FIFO refused) | `s/if mode & 0o077 != 0 \{/if mode \& 0o777 != 0 {/` | 5: G0 W9 D4 N5 F7 |
| P10 device clause asks the name's owner (lstat) | (reviewer R2b: plant.py) | 1: G5c |
| P11 `/dev/null` exempt by name | (reviewer R3) | 1: G10 |

P10 and P11 are the reviewer's (r1). P1-P8 are the ruling's (architect `plants.sh`); P9 is added here because no P1-P8 plant fails G0 (the ruling's "each killed
by a plant" did not hold for G0). F-row names: F1 `new_refuses_a_fifo_another_user_owns_in_a_sticky_dir`, F2
`new_refuses_a_fifo_another_user_owns_in_a_plain_dir`, F5 `dev_null_is_written_whoever_owns_it`, F7
`only_a_stream_another_user_could_read_is_refused`, F8 `new_asks_who_owns_a_fifo`, F10 `new_asks_the_handle_who_owns_a_fifo`,
F11 `replace_asks_the_handle_who_owns_a_fifo`. A builder re-runs every plant on its GREEN commit; a plant that leaves every
row green is a finding.

## 5. Coverage (sentence → rows)

| sentence (CHANGELOG §2.7, spec §2.8, ruling Q1) | rows |
|---|---|
| this user's FIFO whose mode gives group or other any bit is refused, `PermissionDenied` and the text, both writers | G1, G2, F7; P1, P7 |
| ... "named directly or through symbolic links" (final link; directory link in an intermediate component) | G3a, G3b, G4a, G4b |
| a character device neither this user nor root owns other than `/dev/null` is refused, EACCES, through a link or directly | G5a, G5b, G5c, G6, G7; P2, P10 |
| "before any byte" (the reader gets nothing) | `refused_any` in G1-G7; P8 |
| "the test is on the open handle ... a swap after the open do[es] not matter" | F10, F11 (unchanged); P6 |
| written: this user's owner-only FIFO, keeping its mode | G0, W9, D4, N5, me `bughunt_me_01b`; P9 |
| written: a device this user owns; a device root owns; `/dev/null` whoever owns it | G9, G8, F5, F7, G10; P3, P4, P5, P11 |
| another user's FIFO: EACCES (unchanged) | F1-F3, F7 |
| a descriptor is written whoever owns its file (unchanged) | F6 |

## 6. Tests that change (all in the GREEN commit, as Appendix A)

Measured: GREEN code with the RED rows and every old test body (F7's two calls renamed only), whole workspace, umask 022: rc
100, `1238 tests run: 1233 passed, 5 failed, 2 skipped`; the 5 are exactly the rows below.

| row | where (`b69d41e5`) | failure without the change | change |
|---|---|---|---|
| W9 `a_fifo_target_is_written_directly` | `write.rs:1393` | `called Result::unwrap() on an Err value: Custom { kind: PermissionDenied, error: "a FIFO other users could have opened (mode 644): ..." }` | `mkfifo -m 600` |
| D4 `stream_a_fifo_keeps_its_own_mode` | `write.rs:2416` | the same `unwrap` panic | `mkfifo -m 700`; the mode assertion `0o644` → `0o700` |
| N5 `new_writes_into_a_fifo` | `write.rs:2612` | the same `unwrap` panic | `mkfifo_mode(&t, "600")` |
| F7 `only_a_fifo_another_user_owns_is_refused` | `write.rs:2782` | `assertion failed: refuse_shared_stream(&fifo, fifo.uid()).is_ok()` | renamed `only_a_stream_another_user_could_read_is_refused`; a 0600 FIFO: `Ok` for its owner, raw 13 for uid+1; a 0604 FIFO: `PermissionDenied`, `shared_fifo_text(0o604)`; `/dev/null` and a regular file: `Ok` for uid+1; `/dev/zero` when root's: `Ok` for uid 4242 |
| me `bughunt_me_01b_pack_out_to_a_fifo_still_writes` | `crates/me-cli/tests/bughunt.rs:413` | `left: Some(32)` `right: Some(0)`; stderr `me: cannot write the output: the --out file: a FIFO other users could have opened (mode 644): use a new FIFO made with mkfifo -m 600` | `mkfifo` gets `.args(["-m", "600"])` |

Renamed, outcome unchanged: F5 `a_character_device_another_user_owns_is_written` (`write.rs:2751`) →
`dev_null_is_written_whoever_owns_it`, doc comment as Appendix A (`child-result: Ok` still; `/dev/null` is exempt).
Unchanged: F1-F3, F6, F8-F11. These rows would pass on a umask-077 host without the change; the change makes them independent
of umask.

## 7. Callers (origin default heads fetched 2026-12-14)

| repo | io-lib in `Cargo.lock` | io-lib write calls | 0.1.7 breaks its build before its unit? |
|---|---|---|---|
| me `b69d41e5` | path dep, 0.1.6 | `write_private` (`crates/me-cli/src/main.rs:3272`, `write_out`), `existing` (`:2129`) | No: gets 0.1.7 in this PR; §6's row |
| tk `20a2e9ad` | 0.1.5, `vendor/` | `write_private`, 7 sites: `cmd/electrum_decrypt.rs:189`, `cmd/final_word.rs:179`, `cmd/repair.rs:1052`, `cmd/seed_xor.rs:511`, `cmd/seedqr.rs:313`, `:344`, `cmd/slip39.rs:971` (all `crates/mnemonic-toolkit/src/`; confirmed: the ruling's 7) | No (lock and vendor pin 0.1.5) |
| ms `976f54b7` | 0.1.3 | `write_private` (`crates/ms-cli/src/out.rs:278`) | No |
| md `309a6f0b` | 0.1.3, `vendor/` | `write_private` (`crates/md-cli/src/cmd/mod.rs:139`) | No |
| mk `fe8f2bfa` | 0.1.3, `vendor/` | `write_private` (`crates/mk-cli/src/cmd/encode.rs:583`) | No |
| mt `063c1cde` | 0.1.5 | `write_private` (`crates/mt-cli/src/cli.rs:1608`) | No |
| mnemonic-gui `11bf2432` | 0.1.5 (through tk) | none | No |
| mr `0d947a02`, rw `af1b34a9` | none | none (rw has its own `saveload::file::write_private`) | No |

No public item is added, removed or changed: `refuse_shared_stream` and `is_dev_null` are private, so 0.1.7 is a drop-in
for any caller. No caller calls `write_alias` (private). Each re-pin unit (U2-U8: md, mk, ms, mt, tk) pins 0.1.7 instead
of 0.1.6, with the vendor refresh for md, mk and tk; a unit already merged on 0.1.6 gets a pin-only PR (ruling Q4).

## 8. Build gate and review class

Gate, from any directory, cargo env per `C/briefs/cargo-env-standard-1124.md`, with `MNEMONIC_IO_LIB_REQUIRE_USERNS=1`:
`bash /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/build-gate.sh <worktree> origin/master --rows
'(package(mnemonic-io-lib) & test(/^write::tests::(g[0-9]|dev_null_is_written_whoever_owns_it$|only_a_stream_another_user_could_read_is_refused$|a_fifo_target_is_written_directly$|stream_a_fifo_keeps_its_own_mode$|new_writes_into_a_fifo$)/)) | (package(mnemonic-engrave) & test(=bughunt_me_01b_pack_out_to_a_fifo_still_writes))' --rows-expect 21`
(15 G rows + 5 io-lib rows + 1 me row). Run as printed on a local trial of §3 steps 1-4 (measured before the me line was added; the builder's gate includes it): rc 0; `PASS` toolchain, fmt, clippy, `nextest 1238 tests run, 1238 passed, 2 skipped`, `rows 19 matched`,
minisign-pin, docs-only-test, shared-ci, clippy-lib, shells, doc-tests, dev-gates, otp-e2e, picotool-patched, picotool-stock;
`SKIP mutation`. The mutation row prints `SKIP mutation (paused until
2099-12-31 ...)` while `status/mutation-paused-until` holds. The me section has no `receipt = full`, so the build gate is
this local run plus green CI on the pushed head.

Review class (`C/scripts/review-class.sh <worktree> origin/master` on a local trial commit of this unit's files, rc 0): B
(`Cargo.lock`) + C (`write.rs`) + D (tests, CHANGELOG, `Cargo.toml`, the two specs): "s1 Opus design/threat slice with
executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors". The script does not see the holder-visible text
added in `write.rs` (§2.5), which is class A by its own rule ("a printed string added in a file outside class A's list");
the review adds the A lens. Not machine-covered: macOS and FreeBSD at run time (compile-checked for FreeBSD only), a
non-namespace second user, root.

## 9. Proposed FOLLOWUPS lines (listed, not appended; direct-push after the FIX merges)

me `design/FOLLOWUPS.md` (the ruling's four with `repo=mnemonic-engrave`; lint rc 0):

- [iolib-fifo-reader-before-chmod] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-iolib-017-1214.md repo=mnemonic-engrave :: io-lib 0.1.7 cannot see a reader that opened a FIFO while its mode let it in; the same FIFO chmodded to 600 afterwards is written to that reader (the refusal text says to make a new FIFO, not to chmod).
- [iolib-fifo-bsd-acl] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-iolib-017-1214.md repo=mnemonic-engrave :: on macOS and FreeBSD an extended (NFSv4) ACL can grant read on a FIFO with no group or other mode bit, which the 0.1.7 mode test does not see (Linux POSIX ACLs show in the group bits: measured 640).
- [iolib-planted-link-allowed-targets] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-iolib-017-1214.md repo=mnemonic-engrave :: a link another user plants can still steer a 0.1.7 write to this user's owner-only FIFO or to a device root owns that the holder can write (/dev/tty, serial or printer by group).
- [iolib-planted-link-regular-file] status=open grade=I kind=input owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-iolib-017-1214.md repo=mnemonic-engrave :: unconfirmed, triage owed: write_private follows a link another user planted at the output name and replaces its target, so with --replace in a non-sticky shared dir (or on macOS/FreeBSD) the planter picks which file of the holder's is overwritten.

mnemonic-refugium `design/FOLLOWUPS.md` (the ruling's fifth, `repo=mnemonic-refugium`):

- [mr-heir-stream-rule] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-iolib-017-1214.md repo=mnemonic-refugium :: mr heir_plan writes the user's own FIFO of any mode and any device whoever owns it (45-mr.md:5217-5229); io-lib 0.1.7 refuses a FIFO with a group or other bit and another user's terminal; decide whether mr adopts the same rule.

Closing lines (after merge, `<sha>` = the GREEN commit): `[iolib-own-fifo-planted-link]` (me `FOLLOWUPS.md:22066`) and
`[iolib-foreign-chardev-tty]` (`:22069`), each a new line with `status=closed@<sha>`, the other keys carried over.
`[iolib-safe-write-spec-dev-null-row]`: stays open (OPEN-2 ruling); no closing line. Each `kind=secret` line also needs its row in
`coordinator/status/secret-criticals.md`.

## 10. Commands the author ran (rc)

All on `/scratch/cache/fix-iolib-017-1214/wt` at `b69d41e5`, unwrapped cargo (no `build-at-const-path`), env per
`C/briefs/cargo-env-standard-1124.md` plus `MNEMONIC_IO_LIB_REQUIRE_USERNS=1`, umask 022; trial commits dropped before
this commit (this commit holds this doc only). Logs: `/scratch/cache/fix-iolib-017-1214/logs/`.
- §3 step 1 exactly (`red.patch` cut from Appendix A as printed; `cmp` equal to the extraction of this doc's Appendix A):
  `cargo fmt --check -p mnemonic-io-lib` rc 0; the RED command rc 100, `13 tests run: 3 passed, 10 failed, 122 skipped`,
  the 10 FAIL texts of §4.1.
- §6's trial (GREEN code, RED rows, old test bodies, F7's calls renamed only), whole workspace: rc 100, `1238 tests run:
  1233 passed, 5 failed, 2 skipped`, the 5 rows of §6.
- §3 step 2 (`git apply green.diff`; `write.rs` byte-equal to the architect's `write.rs.green`): the G command rc 0, 13 passed.
- §2.6: `cargo update -p mnemonic-io-lib --offline` rc 0, one `Cargo.lock` line (`:613`).
- Plants P1-P9 (`/scratch/cache/fix-iolib-017-1214/plants.sh`, the architect's script with P9 added), each on the GREEN
  `write.rs` with the §2.3 header: each rc 100, the rows of §4.3; the tree restored (`cmp`).
- §2.8's printed ms test, `mkfifo -m 600` form, ms 0.24.0: prints `1`, rc 0.
- `review-class.sh` on the trial commit: rc 0 (B+C+D).
- §8's gate as printed: rc 0 (results in §8).
- `awk` extraction of Appendix A from this file: sha256 `40f5138f06346679...`, equal to the architect's `green.diff`.
- FOLLOWUPS lines of §9 in a scratch file, `followups-lint.py`: rc 0.

## Appendix A. GREEN diff (`green.diff`, apply on `b69d41e5`; sha256 `e02883d1...`)

Applies with `git apply` on `b69d41e5`; §2 and §3 win where they differ.

```diff
diff --git i/crates/me-cli/tests/bughunt.rs w/crates/me-cli/tests/bughunt.rs
index 2d2e623a..51fec304 100644
--- i/crates/me-cli/tests/bughunt.rs
+++ w/crates/me-cli/tests/bughunt.rs
@@ -414,6 +414,7 @@ fn bughunt_me_01b_pack_out_to_a_fifo_still_writes() {
     let dir = tempfile::tempdir().unwrap();
     let ff = dir.path().join("ff");
     let st = std::process::Command::new("mkfifo")
+        .args(["-m", "600"])
         .arg(&ff)
         .status()
         .unwrap();
diff --git i/crates/mnemonic-io-lib/src/write.rs w/crates/mnemonic-io-lib/src/write.rs
index fdd8a280..ff4efcd0 100644
--- i/crates/mnemonic-io-lib/src/write.rs
+++ w/crates/mnemonic-io-lib/src/write.rs
@@ -114,10 +114,13 @@ fn fault(step: Step) -> io::Result<()> {
 /// written directly: open; a FIFO or character device is written as it is, with its own
 /// mode (0.1.6: `/dev/null` is written; before, the mode change failed with `Operation not permitted`); anything else gets
 /// `0o600` on the handle, which refuses the write if it fails, and is truncated if it is a regular file; then write.
-/// A FIFO another user owns is refused with `Permission denied` (EACCES) before any byte is written, in any
-/// directory (Unix): a FIFO planted at the output name would hand its owner the bytes.
+/// Before any byte is written, a stream another user could read from is refused, whatever path or symlink reached
+/// it (Unix; asked of the open handle): a FIFO another user owns, and a character device neither this user nor
+/// root owns other than `/dev/null` (a terminal another user opened), with `Permission denied` (EACCES); this
+/// user's FIFO whose mode gives group or other any bit, with `PermissionDenied` and the text "a FIFO other users
+/// could have opened (mode NNN): use a new FIFO made with mkfifo -m 600".
 ///
-/// Errors are the `std::io::Error` of the system call that failed, unmodified, except the EACCES of another user's FIFO.
+/// Errors are the `std::io::Error` of the system call that failed, unmodified, except those refusals.
 /// On non-Unix there are no mode calls and no directory sync.
 pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
     #[cfg(unix)]
@@ -138,7 +141,7 @@ pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
 pub enum Existing {
     /// Nothing at the name, not even a dangling symlink.
     Absent,
-    /// A standard-stream alias of this process, a FIFO or a character device, named directly or through symlinks. It is written into (except a FIFO another user owns, which the writers refuse) and is never "existing".
+    /// A standard-stream alias of this process, a FIFO or a character device, named directly or through symlinks. It is written into (except a stream another user could read, which the writers refuse) and is never "existing".
     Stream,
     /// A directory, a socket or a symlink loop (more than 40 links), directly or through symlinks: a write to it fails, which is the caller's I/O class.
     NotWritable,
@@ -204,9 +207,9 @@ pub fn existing(path: &Path) -> io::Result<Existing> {
 
 /// Write `bytes` to `path` as a NEW owner-only file, or into a stream; never replace anything.
 ///
-/// A standard-stream alias is written as [`write_private`] writes it. Otherwise `path` is classified with [`existing`]: [`Existing::Exists`] returns `ErrorKind::AlreadyExists` and touches nothing. [`Existing::Stream`] and [`Existing::NotWritable`] are opened in place without creating or truncating and written (a stream keeps its own mode; a FIFO another user owns is refused as [`write_private`] refuses it); a directory, socket or link loop fails at that open with its OS error, and anything else found there (a regular file or a block device: the stream was replaced after the check) returns `ErrorKind::AlreadyExists` with nothing written. [`Existing::Absent`]: the bytes go to a sibling temp `<name>.<pid>.<n>.tmp`, created `0o600` and synced, which is then hard-linked to `path`. A link never replaces, so a file that appeared at `path` meanwhile gets `ErrorKind::AlreadyExists` and is untouched. Where the filesystem has no hard links, `path` is created with `create_new` instead and removed again if the write fails. The temp is removed in every case.
+/// A standard-stream alias is written as [`write_private`] writes it. Otherwise `path` is classified with [`existing`]: [`Existing::Exists`] returns `ErrorKind::AlreadyExists` and touches nothing. [`Existing::Stream`] and [`Existing::NotWritable`] are opened in place without creating or truncating and written (a stream keeps its own mode; a stream another user could read is refused as [`write_private`] refuses it); a directory, socket or link loop fails at that open with its OS error, and anything else found there (a regular file or a block device: the stream was replaced after the check) returns `ErrorKind::AlreadyExists` with nothing written. [`Existing::Absent`]: the bytes go to a sibling temp `<name>.<pid>.<n>.tmp`, created `0o600` and synced, which is then hard-linked to `path`. A link never replaces, so a file that appeared at `path` meanwhile gets `ErrorKind::AlreadyExists` and is untouched. Where the filesystem has no hard links, `path` is created with `create_new` instead and removed again if the write fails. The temp is removed in every case.
 ///
-/// A trailing `/` fails at the open (`Is a directory`) before any temp is written. Errors are the `std::io::Error` of the call that failed, unmodified, except the `AlreadyExists` of an existing name and the EACCES of another user's FIFO. On non-Unix there are no mode calls and no directory sync.
+/// A trailing `/` fails at the open (`Is a directory`) before any temp is written. Errors are the `std::io::Error` of the call that failed, unmodified, except the `AlreadyExists` of an existing name and the refusals of [`write_private`]. On non-Unix there are no mode calls and no directory sync.
 pub fn write_private_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
     #[cfg(unix)]
     {
@@ -231,7 +234,7 @@ pub fn write_private_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
 }
 
 /// Open `path` in place (no create, no truncate): a FIFO or character device is
-/// written as it is, unless [`refuse_foreign_fifo`] refuses it; any other handle
+/// written as it is, unless [`refuse_shared_stream`] refuses it; any other handle
 /// is `AlreadyExists` with nothing written.
 fn open_in_place(path: &Path, bytes: &[u8]) -> io::Result<()> {
     #[cfg(test)]
@@ -245,7 +248,7 @@ fn open_in_place(path: &Path, bytes: &[u8]) -> io::Result<()> {
     let m = f.metadata()?;
     if is_stream_type(&m) {
         #[cfg(unix)]
-        refuse_foreign_fifo(&m, euid())?;
+        refuse_shared_stream(&m, euid())?;
         f.write_all(bytes)
     } else {
         Err(io::Error::from(io::ErrorKind::AlreadyExists))
@@ -382,7 +385,7 @@ fn write_direct(path: &Path, bytes: &[u8]) -> io::Result<()> {
     // A FIFO or character device keeps its own mode and is written as it is.
     if is_stream_type(&m) {
         #[cfg(unix)]
-        refuse_foreign_fifo(&m, euid())?;
+        refuse_shared_stream(&m, euid())?;
         return f.write_all(bytes);
     }
     // F-244. `opts.mode()` above did nothing if `path` already existed, so the
@@ -401,24 +404,56 @@ fn write_direct(path: &Path, bytes: &[u8]) -> io::Result<()> {
     f.write_all(bytes)
 }
 
-/// Refuse a FIFO opened by name that another user owns: EACCES, the error
-/// Linux `fs.protected_fifos` gives an `O_CREAT` open of one in a sticky
-/// world-writable directory, here on every Unix, in every directory, for both
-/// writers (`open_in_place` has no `O_CREAT`, so the kernel never refuses it).
-/// A FIFO this user made is written into. Not refused: a character device (only
-/// root makes one, and in a user namespace `/dev/null` belongs to the overflow
-/// uid) and a descriptor (`write_alias`: the shell that opened it was the
-/// holder's).
+/// Refuse a stream opened by name whose bytes another user could read, asked
+/// of the open handle (`fstat`), never of the name, so the path it was reached
+/// by (a symlink in any component, planted by anyone) does not matter and a
+/// swap after the open changes nothing:
+/// - a FIFO another user owns: EACCES (`Permission denied`);
+/// - a FIFO this user owns whose mode gives group or other any bit (`mode &
+///   0o077`): anyone it let open the FIFO may still hold it open, so a later
+///   chmod does not help. `PermissionDenied` with the text "a FIFO other users
+///   could have opened (mode NNN): use a new FIFO made with mkfifo -m 600";
+/// - a character device neither this user nor root owns, other than the device
+///   `/dev/null` names: EACCES. Any user who opens `/dev/ptmx` owns the
+///   terminal it gets, and can make it writable to all, so another user's
+///   terminal reads back what is written; `/dev/null` is exempt because in a user
+///   namespace it belongs to the overflow uid.
+///
+/// Written: this user's FIFO with no group or other bit, a device this user
+/// or root owns, `/dev/null`, and a descriptor (`write_alias`: the shell that
+/// opened it was the holder's, and nothing here is asked of it).
 #[cfg(unix)]
-fn refuse_foreign_fifo(m: &fs::Metadata, euid: u32) -> io::Result<()> {
+fn refuse_shared_stream(m: &fs::Metadata, euid: u32) -> io::Result<()> {
     use std::os::unix::fs::{FileTypeExt, MetadataExt};
-    if m.file_type().is_fifo() && m.uid() != euid {
-        // EACCES is 13 on Linux, Apple and the BSDs.
+    let t = m.file_type();
+    // EACCES is 13 on Linux, Apple and the BSDs.
+    if t.is_fifo() {
+        if m.uid() != euid {
+            return Err(io::Error::from_raw_os_error(13));
+        }
+        let mode = m.mode() & 0o777;
+        if mode & 0o077 != 0 {
+            return Err(io::Error::new(
+                io::ErrorKind::PermissionDenied,
+                format!(
+                    "a FIFO other users could have opened (mode {mode:03o}): \
+                     use a new FIFO made with mkfifo -m 600"
+                ),
+            ));
+        }
+    } else if t.is_char_device() && m.uid() != euid && m.uid() != 0 && !is_dev_null(m) {
         return Err(io::Error::from_raw_os_error(13));
     }
     Ok(())
 }
 
+/// The handle is the device `/dev/null` names (same `st_rdev`).
+#[cfg(unix)]
+fn is_dev_null(m: &fs::Metadata) -> bool {
+    use std::os::unix::fs::{FileTypeExt, MetadataExt};
+    fs::metadata("/dev/null").is_ok_and(|n| n.file_type().is_char_device() && n.rdev() == m.rdev())
+}
+
 /// `NotOwnerSwapped`: the name now holds a regular file, the handle the FIFO.
 #[cfg(test)]
 fn swap_after_open(path: &Path) -> io::Result<()> {
@@ -1193,6 +1228,9 @@ mod tests {
             "F6" => {
                 write_private(Path::new("/dev/fd/3"), b"SECRET-BYTES").map(|()| "Ok".to_string())
             }
+            "G7" => write_private_new(Path::new("/dev/zero"), b"NEW\n")
+                .and_then(|()| write_private(Path::new("/dev/zero"), b"NEW\n"))
+                .map(|()| "Ok".to_string()),
             other => panic!("unknown child row {other}"),
         };
         match r {
@@ -1200,7 +1238,7 @@ mod tests {
             Err(e) => {
                 match e.raw_os_error() {
                     Some(n) => eprintln!("child-result: Err raw_os_error={n}"),
-                    None => eprintln!("child-result: Err raw_os_error=none"),
+                    None => eprintln!("child-result: Err raw_os_error=none msg={e}"),
                 }
                 std::process::exit(3);
             }
@@ -1394,7 +1432,11 @@ mod tests {
         use std::io::Read;
         let d = tempfile::tempdir().unwrap();
         let t = d.path().join("pipe");
-        let st = Command::new("mkfifo").arg(&t).status().unwrap();
+        let st = Command::new("mkfifo")
+            .args(["-m", "600"])
+            .arg(&t)
+            .status()
+            .unwrap();
         assert!(st.success(), "mkfifo failed");
         let rp = t.clone();
         let reader = std::thread::spawn(move || {
@@ -2418,7 +2460,7 @@ mod tests {
         let d = tempfile::tempdir().unwrap();
         let t = d.path().join("pipe");
         let st = Command::new("mkfifo")
-            .args(["-m", "644"])
+            .args(["-m", "700"])
             .arg(&t)
             .status()
             .unwrap();
@@ -2434,7 +2476,7 @@ mod tests {
         });
         write_private(&t, b"fifo-bytes").unwrap();
         assert_eq!(reader.join().unwrap(), b"fifo-bytes");
-        assert_eq!(mode_of(&t), 0o644);
+        assert_eq!(mode_of(&t), 0o700);
     }
 
     /// D5: a direct write to a regular file whose chmod fails is refused and
@@ -2612,7 +2654,7 @@ mod tests {
     fn new_writes_into_a_fifo() {
         let d = tempfile::tempdir().unwrap();
         let t = d.path().join("pipe");
-        mkfifo(&t);
+        mkfifo_mode(&t, "600");
         let reader = fifo_reader(&t);
         write_private_new(&t, b"fifo-bytes").unwrap();
         assert_eq!(reader.join().unwrap(), b"fifo-bytes");
@@ -2744,11 +2786,11 @@ mod tests {
         refused(&se, &got);
     }
 
-    /// F5: a character device is written whoever owns it: in a user namespace
-    /// `/dev/null` belongs to the overflow uid, not to root.
+    /// F5: `/dev/null` is written whoever owns it: in a user namespace it
+    /// belongs to the overflow uid, not to root (G7: `/dev/zero` is refused there).
     #[cfg(target_os = "linux")]
     #[test]
-    fn a_character_device_another_user_owns_is_written() {
+    fn dev_null_is_written_whoever_owns_it() {
         let d = tempfile::tempdir().unwrap();
         let script = "stat -c 'devnull-uid=%u' /dev/null >&2; \
             timeout 10 \"$0\" --exact write::tests::child --nocapture";
@@ -2775,26 +2817,38 @@ mod tests {
         assert_eq!(String::from_utf8_lossy(&got), "SECRET-BYTES");
     }
 
-    /// F7: the owner test itself, on every Unix (F1-F6 need a user namespace):
-    /// only a FIFO is tested, and only its owner passes.
+    /// F7: the decision itself, on every Unix (F1-F6 and G3-G7 need a user
+    /// namespace): a FIFO passes only for its owner and only with no group or
+    /// other bit; `/dev/null` and a regular file pass for anyone; a device
+    /// root owns passes for any user.
     #[cfg(unix)]
     #[test]
-    fn only_a_fifo_another_user_owns_is_refused() {
+    fn only_a_stream_another_user_could_read_is_refused() {
         use std::os::unix::fs::MetadataExt;
         let d = tempfile::tempdir().unwrap();
         let p = d.path().join("pipe");
-        mkfifo(&p);
+        mkfifo_mode(&p, "600");
+        let q = d.path().join("shared");
+        mkfifo_mode(&q, "604");
         let f = d.path().join("f");
         std::fs::write(&f, b"x").unwrap();
         let fifo = std::fs::metadata(&p).unwrap();
-        assert!(refuse_foreign_fifo(&fifo, fifo.uid()).is_ok());
-        let e = refuse_foreign_fifo(&fifo, fifo.uid().wrapping_add(1)).unwrap_err();
+        assert!(refuse_shared_stream(&fifo, fifo.uid()).is_ok());
+        let e = refuse_shared_stream(&fifo, fifo.uid().wrapping_add(1)).unwrap_err();
         assert_eq!(e.raw_os_error(), Some(13), "got {e}");
+        let shared = std::fs::metadata(&q).unwrap();
+        let e = refuse_shared_stream(&shared, shared.uid()).unwrap_err();
+        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
+        assert_eq!(e.to_string(), shared_fifo_text(0o604));
         for m in [
             std::fs::metadata("/dev/null").unwrap(),
             std::fs::metadata(&f).unwrap(),
         ] {
-            assert!(refuse_foreign_fifo(&m, m.uid().wrapping_add(1)).is_ok());
+            assert!(refuse_shared_stream(&m, m.uid().wrapping_add(1)).is_ok());
+        }
+        let zero = std::fs::metadata("/dev/zero").unwrap();
+        if zero.uid() == 0 {
+            assert!(refuse_shared_stream(&zero, 4242).is_ok());
         }
     }
 
@@ -3263,4 +3317,345 @@ mod tests {
         let e = existing(&l).unwrap_err();
         assert_eq!(e.raw_os_error(), Some(20), "got {e}");
     }
+
+    // ---- architect-iolib-017-1214: rows G1-G9 ----
+
+    /// The refusal text of this user's own FIFO that others could open.
+    #[cfg(unix)]
+    fn shared_fifo_text(mode: u32) -> String {
+        format!(
+            "a FIFO other users could have opened (mode {mode:03o}): \
+             use a new FIFO made with mkfifo -m 600"
+        )
+    }
+
+    #[cfg(unix)]
+    fn mkfifo_mode(p: &Path, mode: &str) {
+        let st = Command::new("mkfifo")
+            .args(["-m", mode])
+            .arg(p)
+            .status()
+            .unwrap();
+        assert!(st.success(), "mkfifo failed");
+    }
+
+    /// Nothing reached the reader, and the child's write failed.
+    #[cfg(target_os = "linux")]
+    fn refused_any(se: &str, got: &[u8]) {
+        assert_eq!(
+            String::from_utf8_lossy(got),
+            "",
+            "a reader got the bytes: {se}"
+        );
+        assert!(se.contains("child-result: Err"), "child stderr: {se}");
+    }
+
+    /// G1: `write_private_new` refuses this user's own FIFO at 0644: PermissionDenied, the text, nothing read.
+    #[cfg(unix)]
+    #[test]
+    fn g1_new_refuses_its_own_fifo_that_others_could_open() {
+        let d = tempfile::tempdir().unwrap();
+        let t = d.path().join("pipe");
+        mkfifo_mode(&t, "644");
+        let reader = fifo_reader(&t);
+        let r = write_private_new(&t, b"fifo-bytes");
+        let got = reader.join().unwrap();
+        assert_eq!(String::from_utf8_lossy(&got), "", "a reader got the bytes");
+        let e = r.unwrap_err();
+        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
+        assert_eq!(e.raw_os_error(), None);
+        assert_eq!(e.to_string(), shared_fifo_text(0o644));
+    }
+
+    /// G2: `write_private` refuses it too, at 0620 (a group bit that is not read).
+    #[cfg(unix)]
+    #[test]
+    fn g2_replace_refuses_its_own_fifo_that_others_could_open() {
+        let d = tempfile::tempdir().unwrap();
+        let t = d.path().join("pipe");
+        mkfifo_mode(&t, "620");
+        let reader = fifo_reader(&t);
+        let r = write_private(&t, b"fifo-bytes");
+        let got = reader.join().unwrap();
+        assert_eq!(String::from_utf8_lossy(&got), "", "a reader got the bytes");
+        let e = r.unwrap_err();
+        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
+        assert_eq!(e.to_string(), shared_fifo_text(0o620));
+    }
+
+    /// G0: this user's own FIFO at 0700 is written, in both writers, and keeps its mode.
+    #[cfg(unix)]
+    #[test]
+    fn g0_its_own_owner_only_fifo_is_written() {
+        let d = tempfile::tempdir().unwrap();
+        let t = d.path().join("pipe");
+        mkfifo_mode(&t, "700");
+        let reader = fifo_reader(&t);
+        write_private_new(&t, b"fifo-bytes").unwrap();
+        assert_eq!(reader.join().unwrap(), b"fifo-bytes");
+        let reader = fifo_reader(&t);
+        write_private(&t, b"fifo-bytes").unwrap();
+        assert_eq!(reader.join().unwrap(), b"fifo-bytes");
+        assert_eq!(mode_of(&t), 0o700);
+    }
+
+    /// TRIAGE T1 (G3a/G3b): the holder owns a 0644 FIFO; uid 1 plants a symlink
+    /// to it at the output name in directory mode `$2`; uid 1 reads the FIFO.
+    #[cfg(target_os = "linux")]
+    const PLANT_LINK: &str = "set -u; d=\"$1/d\"; \
+        mkdir \"$d\" && chmod \"$2\" \"$d\" && mkfifo -m 644 \"$1/holder\" || exit 9; \
+        setpriv --reuid=1 --regid=1 --clear-groups ln -s \"$1/holder\" \"$d/card.bin\" || exit 8; \
+        setpriv --reuid=1 --regid=1 --clear-groups timeout 5 cat \"$1/holder\" >\"$1/got\" & \
+        MNEMONIC_IO_LIB_TARGET=\"$d/card.bin\" \
+        timeout 10 \"$0\" --exact write::tests::child --nocapture; wait";
+
+    /// G4: uid 1 plants a DIRECTORY link `d/sub` to the holder's directory `h`,
+    /// which holds the holder's 0644 FIFO `card.bin`; the holder writes
+    /// `d/sub/card.bin` (the link is an intermediate component); uid 1 reads.
+    #[cfg(target_os = "linux")]
+    const PLANT_DIRLINK: &str = "set -u; d=\"$1/d\"; h=\"$1/h\"; \
+        mkdir \"$d\" \"$h\" && chmod \"$2\" \"$d\" && chmod 755 \"$h\" \
+        && mkfifo -m 644 \"$h/card.bin\" || exit 9; \
+        setpriv --reuid=1 --regid=1 --clear-groups ln -s \"$h\" \"$d/sub\" || exit 8; \
+        setpriv --reuid=1 --regid=1 --clear-groups timeout 5 cat \"$h/card.bin\" >\"$1/got\" & \
+        MNEMONIC_IO_LIB_TARGET=\"$d/sub/card.bin\" \
+        timeout 10 \"$0\" --exact write::tests::child --nocapture; wait";
+
+    #[cfg(target_os = "linux")]
+    fn run_plant(row: &str, script: &str, dir_mode: &str) -> Option<(String, Vec<u8>)> {
+        let d = tempfile::tempdir().unwrap();
+        let out = in_userns(row, row, d.path(), script, &[dir_mode])?;
+        let se = String::from_utf8_lossy(&out.stderr).to_string();
+        let got = std::fs::read(d.path().join("got")).unwrap_or_default();
+        Some((se, got))
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g3a_new_refuses_a_planted_link_to_the_holders_own_fifo() {
+        let Some((se, got)) = run_plant("F2", PLANT_LINK, "0777") else {
+            return;
+        };
+        refused_any(&se, &got);
+        assert!(se.contains(&shared_fifo_text(0o644)), "child stderr: {se}");
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g3b_replace_refuses_a_planted_link_to_the_holders_own_fifo() {
+        let Some((se, got)) = run_plant("F3", PLANT_LINK, "0777") else {
+            return;
+        };
+        refused_any(&se, &got);
+        assert!(se.contains(&shared_fifo_text(0o644)), "child stderr: {se}");
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g4a_new_refuses_a_planted_directory_link_to_the_holders_own_fifo() {
+        let Some((se, got)) = run_plant("F2", PLANT_DIRLINK, "0777") else {
+            return;
+        };
+        refused_any(&se, &got);
+        assert!(se.contains(&shared_fifo_text(0o644)), "child stderr: {se}");
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g4b_replace_refuses_a_planted_directory_link_to_the_holders_own_fifo() {
+        let Some((se, got)) = run_plant("F3", PLANT_DIRLINK, "0777") else {
+            return;
+        };
+        refused_any(&se, &got);
+        assert!(se.contains(&shared_fifo_text(0o644)), "child stderr: {se}");
+    }
+
+    /// TRIAGE T2 (G5) and G6: uid 1 owns a pty, makes it 0666, and reads the
+    /// master. `$3` = `link`: the output name is a symlink uid 1 planted to the
+    /// slave; `$3` = `direct`: the holder names the slave itself.
+    #[cfg(target_os = "linux")]
+    const PLANT_TTY: &str = "set -u; d=\"$1/d\"; \
+        mkdir \"$d\" && chmod \"$2\" \"$d\" || exit 9; \
+        setpriv --reuid=1 --regid=1 --clear-groups python3 -I \"$1/pty.py\" \"$d\" & \
+        i=0; while [ ! -e \"$d/ready\" ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; \
+        [ -e \"$d/ready\" ] || exit 8; \
+        if [ \"$3\" = link ]; then t=\"$d/card.bin\"; \
+        elif [ \"$3\" = ownlink ]; then t=\"$1/own.bin\"; ln -s \"$(cat \"$d/name\")\" \"$t\" || exit 7; \
+        else t=$(cat \"$d/name\"); fi; \
+        stat -L -c 'tty-uid=%u mode=%a' \"$t\" >&2; \
+        MNEMONIC_IO_LIB_TARGET=\"$t\" \
+        timeout 10 \"$0\" --exact write::tests::child --nocapture; wait; \
+        cp \"$d/got\" \"$1/got\"";
+
+    #[cfg(target_os = "linux")]
+    const PTY_PY: &str = "import os,pty,sys,select\n\
+d=sys.argv[1]\n\
+m,s=pty.openpty()\n\
+n=os.ttyname(s)\n\
+os.chmod(n,0o666)\n\
+os.symlink(n,d+'/card.bin')\n\
+open(d+'/name','w').write(n)\n\
+open(d+'/ready','w').close()\n\
+r,_,_=select.select([m],[],[],8)\n\
+data=os.read(m,100) if r else b''\n\
+open(d+'/got','wb').write(data)\n";
+
+    #[cfg(target_os = "linux")]
+    fn planted_tty(row: &str, how: &str) -> Option<(String, Vec<u8>)> {
+        let d = tempfile::tempdir().unwrap();
+        std::fs::write(d.path().join("pty.py"), PTY_PY).unwrap();
+        std::fs::set_permissions(
+            d.path().join("pty.py"),
+            std::fs::Permissions::from_mode(0o644),
+        )
+        .unwrap();
+        let out = in_userns(row, row, d.path(), PLANT_TTY, &["0777", how])?;
+        let se = String::from_utf8_lossy(&out.stderr).to_string();
+        let got = std::fs::read(d.path().join("got")).unwrap_or_default();
+        Some((se, got))
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g5a_new_refuses_a_planted_link_to_another_users_tty() {
+        let Some((se, got)) = planted_tty("F2", "link") else {
+            return;
+        };
+        assert!(se.contains("tty-uid=1 "), "plant did not run: {se}");
+        refused_any(&se, &got);
+        assert!(
+            se.contains("child-result: Err raw_os_error=13"),
+            "child stderr: {se}"
+        );
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g5b_replace_refuses_a_planted_link_to_another_users_tty() {
+        let Some((se, got)) = planted_tty("F3", "link") else {
+            return;
+        };
+        assert!(se.contains("tty-uid=1 "), "plant did not run: {se}");
+        refused_any(&se, &got);
+        assert!(
+            se.contains("child-result: Err raw_os_error=13"),
+            "child stderr: {se}"
+        );
+    }
+
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g6_another_users_tty_named_directly_is_refused() {
+        let Some((se, got)) = planted_tty("F3", "direct") else {
+            return;
+        };
+        assert!(se.contains("tty-uid=1 "), "plant did not run: {se}");
+        refused_any(&se, &got);
+        assert!(
+            se.contains("child-result: Err raw_os_error=13"),
+            "child stderr: {se}"
+        );
+    }
+
+    /// G5c: the holder's own link to another user's tty is refused too: the
+    /// handle is asked, not the link (a link-owner test writes it).
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g5c_another_users_tty_through_the_holders_own_link_is_refused() {
+        let Some((se, got)) = planted_tty("F2", "ownlink") else {
+            return;
+        };
+        assert!(se.contains("tty-uid=1 "), "plant did not run: {se}");
+        refused_any(&se, &got);
+        assert!(
+            se.contains("child-result: Err raw_os_error=13"),
+            "child stderr: {se}"
+        );
+    }
+
+    /// G10: `/dev/null` reached through a link, in a user namespace (the
+    /// overflow uid's), is written by both writers: exempt by device, not name.
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g10_dev_null_through_a_link_is_written_whoever_owns_it() {
+        for row in ["F2", "F3"] {
+            let d = tempfile::tempdir().unwrap();
+            let script = "ln -s /dev/null \"$1/n\" || exit 9; \
+                stat -L -c 'devnull-uid=%u' \"$1/n\" >&2; \
+                MNEMONIC_IO_LIB_TARGET=\"$1/n\" \
+                timeout 10 \"$0\" --exact write::tests::child --nocapture";
+            let Some(out) = in_userns("G10", row, d.path(), script, &[]) else {
+                return;
+            };
+            let se = String::from_utf8_lossy(&out.stderr).to_string();
+            assert!(
+                !se.contains("devnull-uid=0\n"),
+                "/dev/null is root's here: {se}"
+            );
+            assert!(se.contains("child-result: Ok"), "{row}: child stderr: {se}");
+        }
+    }
+
+    /// G7: in a user namespace `/dev/zero` is the overflow uid's, not root's and
+    /// not `/dev/null`: a device another user owns, refused EACCES.
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g7_a_device_another_user_owns_is_refused() {
+        let d = tempfile::tempdir().unwrap();
+        let script = "stat -c 'devzero-uid=%u' /dev/zero >&2; \
+            timeout 10 \"$0\" --exact write::tests::child --nocapture";
+        let Some(out) = in_userns("G7", "G7", d.path(), script, &[]) else {
+            return;
+        };
+        let se = String::from_utf8_lossy(&out.stderr).to_string();
+        assert!(
+            !se.contains("devzero-uid=0\n"),
+            "/dev/zero is root's here: {se}"
+        );
+        assert!(
+            se.contains("child-result: Err raw_os_error=13"),
+            "child stderr: {se}"
+        );
+    }
+
+    /// G8: a device root owns (`/dev/zero`, outside a namespace) is written by both writers.
+    #[cfg(unix)]
+    #[test]
+    fn g8_a_device_root_owns_is_written() {
+        if root_skip("G8") {
+            return;
+        }
+        use std::os::unix::fs::MetadataExt;
+        if !std::fs::metadata("/dev/zero").is_ok_and(|m| m.uid() == 0) {
+            eprintln!("G8 SKIP: /dev/zero is not root's");
+            return;
+        }
+        write_private_new(Path::new("/dev/zero"), b"NEW\n").unwrap();
+        write_private(Path::new("/dev/zero"), b"NEW\n").unwrap();
+    }
+
+    /// G9: this user's own pty, named directly, is written (no namespace).
+    #[cfg(target_os = "linux")]
+    #[test]
+    fn g9_its_own_tty_is_written() {
+        let d = tempfile::tempdir().unwrap();
+        std::fs::write(d.path().join("pty.py"), PTY_PY).unwrap();
+        let mut py = Command::new("python3")
+            .arg("-I")
+            .arg(d.path().join("pty.py"))
+            .arg(d.path())
+            .spawn()
+            .unwrap();
+        let ready = d.path().join("ready");
+        for _ in 0..100 {
+            if ready.exists() {
+                break;
+            }
+            std::thread::sleep(std::time::Duration::from_millis(100));
+        }
+        let name = std::fs::read_to_string(d.path().join("name")).unwrap();
+        write_private_new(Path::new(&name), b"PTY-BYTES").unwrap();
+        py.wait().unwrap();
+        assert_eq!(std::fs::read(d.path().join("got")).unwrap(), b"PTY-BYTES");
+    }
 }
```
