# Changelog

All notable changes to mnemonic-io-lib are documented here. Earlier versions are recorded only in mnemonic-engrave's git history.

## [Unreleased]

0.1.9, not released.

### Security

- The history-purge recipes remove an entry whose command words are typed with more than one blank between them.
- The zsh recipe removes the whole of an entry that was typed on several lines. The purge block says that the bash
  `sed` removes only the line that names the command, and what to do instead.
- The zsh and bash recipes clean the real file when the history file is a symbolic link. Before, the entry could stay
  in the file the link named.
- The zsh and bash recipes run with the `sed` of macOS. Before, `sed` failed there after the entry had been written
  to disk. Not yet run on a Mac.
- The bash recipe keeps the older history lines and the lines another terminal saved. Before, `history -w` replaced
  the file by what the shell held in memory.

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
