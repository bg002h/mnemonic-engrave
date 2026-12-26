# Changelog

All notable changes to mnemonic-io-lib are documented here. Earlier versions are recorded only in mnemonic-engrave's git history.

## [Unreleased]

### Changed

- `remedy::history_purge_recipes` finds a command also when it was typed on several lines, with quotes or with more blanks. The
  zsh and bash recipes take out every command with those words, and `remedy::history_purge_block` says so.
- `command` goes into a `sed -E` pattern: a caller that hands over an expression of its own writes an extended one.

### Fixed

- The zsh and bash steps for taking a typed secret out of the shell history work with the `sed` of macOS and FreeBSD as well as
  GNU's. On macOS they removed nothing. They also keep a history file that is a symbolic link, and clean the file that it leads
  to. If bash cannot write its history file, nothing is removed and the step says so. If `sed` reports an error nothing is
  changed, and if copying back fails the cleaned history stays in `"$HISTFILE.clean"`.

## [0.1.8] - 2026-12-26

### Added

- `write::write_private_nonterminal` and `write::TerminalOutput`: `write_private` that refuses a terminal, asked of the
  open handle.
- `write::names_stdio_stream` is public.

### Changed

- On non-Unix systems the writers print a warning to stderr: owner-only permissions cannot be set there.
- An output name that ends in `/` or `/.` fails at the open, before a temp file is made.
- A standard-stream alias reached through a symlink is used only where the kernel lets this user follow that link.

### Fixed

- `same_file` asks the descriptor, not the path, what `/dev/stdin`, `/dev/stdout`, `/dev/stderr` or `/dev/fd/N` is open on. On macOS a stat of such a name finds a device, so an output spelled `/dev/stdout` and redirected onto an input was not recognised as the same file. Tested on Linux with the macOS answer simulated; not yet run on a Mac.

## [0.1.7] - 2026-12-14

### Security

- `write_private` and `write_private_new` refuse, before any byte, this user's FIFO whose mode gives group or other any bit, and a character device neither this user nor root owns other than `/dev/null` (another user's terminal); the test is on the open handle, so symlinks in the path and a swap after the open do not matter.

## [0.1.6] - 2026-12-14

### Added

- `write::existing` and `write::Existing`: what is at an output name (absent, a stream, not writable, or an existing file), for the constellation rule that a file a tool writes is new unless `--replace` is given.
- `write::write_private_new`: writes a new owner-only file and never replaces one (a temp file hard-linked into place, or `create_new` where links are unsupported), or writes into a stream.

### Fixed

- `write_private` writes into `/dev/null` and other character devices, and into FIFOs the user owns, which keep their own mode; it failed with Operation not permitted on a device the user does not own. A FIFO another user owns is refused with Permission denied, also for root (0.1.5's mode change refused it with Operation not permitted for every user but root), by `write_private` and `write_private_new` alike and in any directory: a FIFO planted at an output name would hand its owner the bytes. A descriptor named as `/dev/stdout` or `/dev/fd/N` is written whoever owns its file. A regular file whose mode cannot be set is still refused.
