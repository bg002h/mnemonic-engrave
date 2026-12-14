# Changelog

All notable changes to mnemonic-io-lib are documented here. Earlier versions are recorded only in mnemonic-engrave's git history.

## [0.1.6] - unreleased

### Added

- `write::existing` and `write::Existing`: what is at an output name (absent, a stream, not writable, or an existing file), for the constellation rule that a file a tool writes is new unless `--replace` is given.
- `write::write_private_new`: writes a new owner-only file and never replaces one (a temp file hard-linked into place, or `create_new` where links are unsupported), or writes into a stream.

### Fixed

- `write_private` writes into `/dev/null` and other character devices and FIFOs, which keep their own mode; it failed with Operation not permitted on a device the user does not own. A regular file whose mode cannot be set is still refused.
