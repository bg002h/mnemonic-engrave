# FIX: me-A, md-codec 0.48.7 to 0.50.0 (md-authoring adoption)

Class: small fix. Daybreak me-A (PR #117).

## 1. The pin move

`crates/me-cli/Cargo.toml` md-codec rev: c8cde234 (md-codec 0.48.7) to 309a6f0b (md-codec 0.50.0, tag md-codec-v0.50.0).

## 2. The delta, and whether me calls it

Grep of `crates/me-cli/src` for `policy_shape|skeleton|to_miniscript_descriptor|render_codex32_grouped|policy_type_checks|NotMiniscript|authoring`
finds only `md_codec::authoring` (`md1.rs` lines 83, 85, 112, 113, 403).

- 0.49.0: thresh summaries, `policy_type_checks`, `SkeletonError::NotMiniscript`, the `to_miniscript_descriptor` chain check.
  me calls none of these (`skeleton`, `to_miniscript_descriptor*`: no match).
- 0.49.1: `render_codex32_grouped` deprecated. me does not call it (no match).
- 0.50.0: `authoring` (the checked writer), and MD-09's `policy_shape` change. me calls `md_codec::authoring::split` (`md1.rs:403`);
  me does not call `policy_shape` (no match).

## 3. Unreachability of the four refusals

`authoring::split` refuses a policy that fails the miniscript type check, a key with no origin, a zero-delay relative lock, or an `older()` value containing bits BIP 68 discards (`RelativeTimelockTruncated`).
No wallet `me` admits reaches them: it caps keys at 20 (15 under a bare `sh`), needs every key's origin to match its depth, and reads
no time locks. So every card `me` minted before is minted the same, and exit codes are unchanged.
