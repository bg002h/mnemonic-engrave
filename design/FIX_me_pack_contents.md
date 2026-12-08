# FIX: `me sysw pack` lists what it packed; `me sysw show` counts and names records

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08. Track: small fix. Base: me `master` `c7a1fd62`.
- Ruling that binds (Brian 2026-12-08; coordinator `memory/me-pack-lists-contents-1208.md`): pack exactly as
  written (24 words on one line or in one quoted argument = one 24-word seed; two lines or two arguments = two
  12-word seeds; no refusal, no two-readings notice). "The output should say: one 24 word seed phrase packed or
  packed two 12 word seed phrases...the pack command should list the contents of the pack, even if many different
  types of strings". And `me sysw show` "prints the number of records and each record's kind/word count, never the
  words: Yes".
- Prototype: `design/FIX_me_pack_contents.proto.patch` (code, tests, golden; `cargo fmt` clean). It was applied to
  `c7a1fd62`, measured (§7, §8) and removed. The builder may transcribe it; this document, not the patch, is
  normative.
- Ruled by Brian 2026-12-08 (defaults kept): **BRIAN?-1** (§3.3: what `show` can say about a SEALED section) and **BRIAN?-2** (§2.4: record
  order in pack's list). Each has a stated default; the build may proceed on the defaults.

## 1. The defect (measured on `c7a1fd62`)

`me sysw pack` names its records only inside the sealing paragraph, by index and class:
`sealing:  SEALED — this payload holds secret material (record 0 (BIP-39 mnemonic), record 1 (BIP-39
mnemonic)), so it is encrypted ...` (`crates/me-cli/src/main.rs:4296-4310`). Nothing says how big each record
is, so 24 words on one line and the same 24 words as two 12-word lines differ only by `record 0` versus
`record 0, record 1` (coordinator `agent-reports/gate-me90-fold-demo-1208.md`, cases 3a/3b and 4c/4d). A payload
with no secret record names no record at all. The success card (`print_pack_card`, `main.rs:3711-3717`) is the
digest and the re-print command only.

`me sysw show` on a sealed container prints `sealed`, `pub_len`, `ct_len`, `identity` (stdout) and `digest:`
(stderr) and nothing about the sealed records (`main.rs:3626-3686`). On a cleartext container it prints one line
per record (`print_records`, `main.rs:3962`); a secret record there reads `secret record 0: BIP-39 mnemonic —
not shown` (`main.rs:4151`), with no word count and no total.

## 2. `me sysw pack`: the contents list (DECIDED)

### 2.1 Where and when

- **stderr**, like every other line `pack` prints. stdout stays the container (or is empty with `--out`), so
  `me sysw pack ... > p.bin` and pipes stay clean. `pack` has no `--json` (measured: `main.rs` has no `json` flag
  on `sysw`), so there is no JSON form.
- Printed by `print_pack_card`, **after a successful write and before `digest:`**, on the `--out`, stdout and
  `--region` paths alike. F-605's rule holds: a failed write prints no `packed:` line (§7 row 9).
- The list is computed from the records as packed: after `--as` turned a descriptor into records, and after the
  automatic `now:` record was appended (it is listed, last).
- The sealing paragraph, the passphrase block, `strength:` and every warning are unchanged.

### 2.2 The texts

First line: `packed:   <n> record` when n is 1, else `packed:   <n> records` (label padded to 10 columns, like
`digest:   `). Then one line per record, indented 10 spaces (the `re-print it with:` indent):

    packed:   2 records
              record 0: BIP-39 seed phrase, 12 words — sealed
              record 1: BIP-39 seed phrase, 12 words — sealed

Line form: `          record <i>: <summary> — <place>`. `<place>` is `sealed` when the container is sealed and
the record is secret-class (it went into the ciphertext); otherwise `in the clear` (public records always; secret
records under `--no-passphrase`). The class is `sysw::classify_with(record, admission)`, the same call `split`
uses, so an unsigned `tx:` admitted by `--allow-unsigned-inputs` is listed as a transaction.

`<summary>` per class (`sysw::record::Class`, `crates/me-cli/src/sysw/record.rs:49-85`; every class `classify_with`
can return, `sysw/mod.rs:447-537`):

| Class | how it is recognised | `<summary>` | secret? |
| --- | --- | --- | --- |
| `Mnemonic` | BIP-39 **English** only, 12/15/18/21/24 words (`parse_in_normalized(English)`; any other language is `Unknown` and refused before the list) | `BIP-39 seed phrase, <w> words` (w = whitespace-separated words) | yes |
| `Codex32Secret` | a constellation `ms1` (`validate_record` -> `RecordKind::Ms`) | `codex32 secret (ms1), <c> characters` (c = characters of the record) | yes |
| `Passphrase` | `pass:<hex>` | `passphrase (pass:)` (no length: it would narrow a guess) | yes |
| `Preimage` | an `ms1` kind-0x03 plate (`--pack-preimage`) | `hashlock preimage plate (ms1)` | yes |
| `Phrase` | `phrase:<hex>` (`--pack-preimage`) | `hashlock phrase (phrase:)` | yes |
| `FreeText` | `text:<hex>` | `free text (text:), <b> bytes` (b = decoded body) | no |
| `Descriptor` | a descriptor the host admits (`--as descriptor`) | `descriptor` | no |
| `MdMk` | `md1`/`mk1` | `md1 string` or `mk1 string` (by the first three characters, case-insensitive) | no |
| `Mt` | `mt1` | `mt1 chunk` | no |
| `Mr` | `mr1` | `mr1 string` | no |
| `Tx` | `tx:<hex>` | `raw transaction (tx:), <b> bytes` (b = decoded body) | no (bearer) |
| `Key` | `key:<hex>` | `cosigner key (key:)` | no |
| `Hash` | `hash:[<kind>:]<hex>` | `<kind> hashlock (hash:)` (kind token `sha256`, `hash256`, `ripemd160`, `hash160`) | no |
| `Now` | `now:` | `pack time (now:)` | no |
| `Address`, `Unknown` | never returned for a packed record (`Address` is never produced; `Unknown` is refused by `admit_check` before the list) | `show` only: the class name, `address` / `unrecognised record` | no |

No line carries a word, a character, a hash or a hex byte of any record (secret or public): the public classes
say kind and size only, so the list is safe to paste into a bug report. (The public records' own content stays
where it is today: `show`'s per-record lines and the descriptor identification block.)

### 2.3 Brian's two cases, as printed (prototype, measured)

    $ me sysw pack --in r24.txt --out o1.bin          # 24 words on one line
    ...
    strength: 12 words — at or above the threshold
    packed:   1 record
              record 0: BIP-39 seed phrase, 24 words — sealed
    digest:   none — this payload has no public section
              re-print it with: me sysw show o1.bin

    $ me sysw pack --in r12x2.txt --out o2.bin        # two 12-word lines
    ...
    packed:   2 records
              record 0: BIP-39 seed phrase, 12 words — sealed
              record 1: BIP-39 seed phrase, 12 words — sealed
    digest:   none — this payload has no public section
              re-print it with: me sysw show o2.bin

### 2.4 Order: BRIAN?-2 (default: as given)

DEFAULT: pack lists records **in the order given**, numbered as every other `pack` message numbers them
(`record <i>, as given (records count from 0)`, the sealing paragraph's `record 0 (...)`). The container does not
keep that order: `split` (`sysw/mod.rs:780-804`) puts public records in the public section and secret ones in the
ciphertext, and `--no-passphrase` appends the secret ones after the public ones (`sysw/mod.rs:605-612`). So
`show`, which numbers within the container, can number the same record differently: packing `SEED` then `TEXT`
with `--no-passphrase` gives pack `record 0: BIP-39 seed phrase, 12 words` and show `public record 0: free text`,
`secret record 1: BIP-39 seed phrase, 12 words — not shown` (measured; the changed test in §9 pins it). The
alternative is to list in container order (public, then secret), which makes pack and show agree and makes pack's
list disagree with pack's own other messages. The labels already differ (`record` vs `public record`/`secret
record`). The manual sentence of §6 states the difference.

## 3. `me sysw show`

### 3.1 The count line (DECIDED)

stdout, after `identity:` and before the stderr `digest:` line and the per-record lines:

- cleartext container: `records:  <n>`, n = records in the public section (0 for an empty one).
- sealed container: `records:  <n> in the clear; the sealed section's records cannot be counted or named without
  the passphrase` (one line; n as above). This is the default of BRIAN?-1.

### 3.2 Per-record lines (DECIDED)

The `secret record <i>: <class name> — not shown` line (`main.rs:4151`, classes `Mnemonic`, `Codex32Secret`,
`Passphrase`, `Preimage`) takes §2.2's `<summary>` instead of the class name:
`secret record 0: BIP-39 seed phrase, 12 words — not shown`. The `phrase:` line (`main.rs:4134`) is already
`hashlock phrase (phrase:)`, unchanged. Every public line is unchanged (they already name the kind; `md1/mk1`,
`mt1 chunk`, the tx and descriptor blocks, the mt set lines). `show` still never prints a secret.

### 3.3 What `show` can know about a sealed section: BRIAN?-1 (default: option A)

The kinds and sizes of a sealed container's secret records are **inside the ciphertext**. The header carries only
`ct_len`, which (measured) equals the sealed plaintext's byte length: 93 for the 12-word vector `abandon ... about`
(93 characters), 169 for two 12-word phrases. `show` takes no passphrase, and no `me` verb opens a sealed container
today (`sysw::open` is library-only: "The OPEN side (library API only; no `me` verb opens)", `sysw/mod.rs:175`).
So the ruling's "number of records and each record's kind" cannot be met for a sealed section without one of:

| Option | What `show` prints for a sealed container | Cost |
| --- | --- | --- |
| **A (default, this FIX)** | the count of public records and the §3.1 sentence | Brian's ruling is met for cleartext containers and for pack, not for show on a sealed one. No format change. |
| B: `me sysw show --passphrase-ask FILE` | prompts `passphrase: ` (rpassword, as `pack --passphrase-ask`), opens the container on the host, and lists the sealed records as `sealed record <j>: <summary> — not shown` after the public lines, with `records:  <n>` counting both sections. Wrong passphrase: `me: wrong passphrase, or this payload has been altered (the authentication tag cannot tell which)` (the existing `OpenFailed` text), exit 1. | the first `me` verb that decrypts a sealed payload: the secret records are in host memory (Zeroizing) while their kinds are read; a new flag, help text, manual row and tests. No format or device change. |
| C: a public manifest of kinds | the full list, with no passphrase | a wire change: a manifest record in the public section changes the digest and the device's public-record parse (seedhammer fork, Go), the container spec (§5) and the vectors; and anyone holding the file or reading the flash learns that it holds, e.g., "one 24-word BIP-39 seed phrase" without the passphrase. `ct_len` already gives the sealed byte length, but a manifest names the kinds outright. |

Recommendation: A now; B if Brian wants `show` to list sealed contents (it costs no format change and leaks
nothing to a file holder); C not recommended. If B is ruled, its texts above are the spec, and its RED rows are a
follow-on (not in this document's rows).

## 4. Code shape (one file: `crates/me-cli/src/main.rs`)

1. New `record_summary(record, class) -> String`: §2.2's table. Shared by pack and show.
2. New `pack_contents(records, sealed, admission) -> Vec<String>`: the `packed:` line and the record lines.
3. In `SyswCmd::Pack`, compute `pack_contents(&recs, passphrase.is_some(), admission)` immediately before
   `sysw::pack_with(take(recs), ...)` (`main.rs:3501`: `recs` is moved there), and pass it to both
   `print_pack_card` calls (`:3572`, `:3583`).
4. `print_pack_card(blob, out, contents)` prints the contents lines first, then `print_digest` and the re-print
   line as today.
5. `SyswCmd::Show`: after the `identity:` `outln!` (`:3679-3682`) and before `print_digest`, print §3.1's line
   (n = 0 for an empty public section, else the count of `\n`-separated records).
6. `print_classified_line` (`:4150-4152`): the secret arm prints `record_summary(r, class)` in place of
   `class_name(class)`.

No library (`sysw/`) change, no wire change, no device change, no `--help` change (no help string describes what
`pack` or `show` print; measured: `SyswCmd` doc comments `main.rs:258-495`).

## 5. Spec delta (`design/SPEC_systemwide_payloads.md` §5.6)

Insert after the paragraph that ends "stdout may be a redirected blob." (`:951-954@c7a1fd62`), as a new paragraph:

> **AMENDED (FIX_me_pack_contents, ruling Brian 2026-12-08):** after a successful write and before the digest,
> `pack` lists what it packed on stderr: `packed:   <n> record` (or `records`), then one line per record in the
> order given, `          record <i>: <summary> — sealed` or `— in the clear`, with the summaries of
> FIX_me_pack_contents §2.2 (for example `BIP-39 seed phrase, 24 words`). No line carries a word, character, hash
> or byte of a record. `show` prints `records:  <n>` after `identity:`, where `<n>` counts the public section's
> records; for a sealed container the line goes on `in the clear; the sealed section's records cannot be counted or
> named without the passphrase`. A secret record in a cleartext container is shown as `secret record <i>:
> <summary> — not shown`.

(If BRIAN?-1 rules B or C, this paragraph's last two sentences change with it.)

`design/SPEC_constellation_cli_uniformity.md`: no change (it does not specify `sysw` output; measured, its only
`sysw show` mention is `:1264`, about printed commands).

## 6. Toolkit manual lockstep (mnemonic-toolkit `docs/manual/src/40-cli-reference/48-me.md`, read at tk `d5920241`)

The brief names `745-sysw-pack.md` and a show page; they exist only in the GUI manual (`docs/manual-gui/src/74-me/745-sysw-pack.md`, `746-sysw-show.md`), which describes form fields and output masking, not printed text, so they need no edit (measured:
`git ls-tree -r origin/master docs/manual/src/` holds only `40-cli-reference/48-me.md` for `me`). Every edit is in
`48-me.md`:

1. `:170-172`, old: "Every pack / prints the payload's digest; [`me sysw show`](#me-sysw-show) re-prints / it."
   New: "Every pack lists what it packed, one line per record (its kind and size, such as a seed phrase's word
   count, never the record itself), then prints the payload's digest; [`me sysw show`](#me-sysw-show) re-prints
   the digest and counts the records. The list numbers records in the order you gave them; `show` numbers them
   as the container stores them, public records first."
2. After `:214` (tx-text example, `strength: no passphrase — BELOW the threshold`), insert:
   `packed:   9 records` / `          record 0: mt1 chunk — in the clear` / `...` /
   `          record 8: mt1 chunk — in the clear`.
3. `:232`, old `# A seed phrase: sealed, with a generated passphrase on stderr`, new
   `# A 12-word seed phrase: sealed, with a generated passphrase on stderr`; after `:240`
   `strength: 12 words — at or above the threshold`, insert `packed:   1 record` /
   `          record 0: BIP-39 seed phrase, 12 words — sealed`.
4. `:282-283`, old: "Print what a container holds, and its digest. Secret records are named / by class, never
   shown." New: "Print what a container holds, and its digest. It counts the records it can read and names each
   by kind (a secret record also by its size, such as a seed phrase's word count), never the secret. The records of a SEALED container are inside
   its ciphertext: `show` takes no passphrase, so it cannot count or name them and says so."
5. `:298` (after `identity: 637c...`), insert `records:  9`.
6. After the worked example's closing fence (`:304`), add a second example:
   `$ me sysw show seed.bin` / `sealed:   true` / `pub_len:  0` / `ct_len:   <the sealed bytes>` /
   `identity: <64 hex digits; the salt makes it differ on every pack>` /
   `records:  0 in the clear; the sealed section's records cannot be counted or named without the passphrase` /
   `digest:   none — this payload has no public section` (measured on `c7a1fd62` for the first four lines with the
   12-word vector; the `records:` line is the prototype's).

The toolkit PR lands after the me PR. If BRIAN?-1 rules B, item 4's last sentence and item 6 change with it, and a
`--passphrase-ask` row joins a new `me sysw show` Flags table.

## 7. RED rows (run on `c7a1fd62`, the new test file as a scratch change, then removed)

Environment: `PATH=$HOME/.local/go/bin:$HOME/.cargo/bin:$PATH` (`cargo 1.97.0-nightly (eb9b60f1f 2026-04-24)`, no `rust-toolchain.toml`),
`CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only`,
`TMPDIR=/scratch/cache/tmp/fix-me-pack-contents`, `. ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY
build-at-const-path`. Scratch change: `crates/me-cli/tests/sysw_pack_contents.rs` from the proto patch only.

    cargo nextest run --locked -p mnemonic-engrave --test sysw_pack_contents --test sysw_cli --build-jobs 6 -j 6 --no-fail-fast

RED (rc 100), pasted:

    FAIL (108/119) mnemonic-engrave::sysw_pack_contents pack_contents_go_to_stderr_and_stdout_stays_the_blob
    FAIL (109/119) mnemonic-engrave::sysw_pack_contents pack_lists_a_descriptor_record_and_the_md1_strings_it_became
    FAIL (111/119) mnemonic-engrave::sysw_pack_contents pack_lists_every_record_kind_without_its_secret
    FAIL (112/119) mnemonic-engrave::sysw_pack_contents pack_lists_one_24_word_phrase_as_one_record
    FAIL (113/119) mnemonic-engrave::sysw_pack_contents pack_lists_preimage_records_without_their_secret
    FAIL (114/119) mnemonic-engrave::sysw_pack_contents show_counts_and_names_records_without_the_secret
    PASS (115/119) mnemonic-engrave::sysw_pack_contents the_contents_list_prints_only_after_a_successful_write
    FAIL (116/119) mnemonic-engrave::sysw_pack_contents pack_lists_two_12_word_phrases_as_two_records
    FAIL (117/119) mnemonic-engrave::sysw_pack_contents show_on_a_sealed_container_says_what_it_cannot_list
    Summary [   0.258s] 119 tests run: 111 passed, 8 failed, 0 skipped

Every failure is the missing text, not a failed pack: each panics at its `contains`/`ends_with` assertion, after
`assert_eq!(r.code, 0)` passed.

| # | test (new, `crates/me-cli/tests/sysw_pack_contents.rs`) | RED reason (pasted, first line) | after the fix |
| - | --- | --- | --- |
| 1 | `pack_lists_one_24_word_phrase_as_one_record` | `:126` `want "packed:   1 record\n          record 0: BIP-39 seed phrase, 24 words — sealed\ndigest:   " in:` (stderr starts `sealing:  SEALED — this payload holds secret material (record 0 (BIP-39 mnemonic))`) | that text in stderr; the phrase absent |
| 2 | `pack_lists_two_12_word_phrases_as_two_records` | `:136` `want "packed:   2 records\n          record 0: BIP-39 seed phrase, 12 words — sealed\n          record 1: BIP-39 seed phrase, 12 words — sealed\ndigest:   "` | that text; both phrases absent |
| 3 | `pack_lists_every_record_kind_without_its_secret` | `:177` `want "packed:   19 records\n          record 0: BIP-39 seed phrase, 12 words — sealed\n          record 1: codex32 secret (ms1), 50 characters — sealed\n ...` | the 19-line list (§2.2's summaries for Mnemonic, Codex32Secret, Passphrase, FreeText 13 bytes, md1, mk1 x2, Key, sha256 and hash160 Hash, Tx 222 bytes, Mr, Mt x6, the appended Now); seed, ms1, `pass:` record and the hex of `signet` absent; `show` prints `records:  16 in the clear; the sealed section's records cannot be counted or named without the passphrase` |
| 4 | `pack_lists_preimage_records_without_their_secret` | `:195` `want "packed:   2 records\n          record 0: hashlock preimage plate (ms1) — sealed\n          record 1: hashlock phrase (phrase:) — s...` | that text; plate, `phrase:` record and `correct horse battery staple` absent |
| 5 | `pack_lists_a_descriptor_record_and_the_md1_strings_it_became` | `:213` `want "packed:   1 record\n          record 0: descriptor — in the clear\ndigest:   "` | that text for `--as descriptor`; for `--as md1`, `packed:   <n> record(s)` with n = the count of `: md1 string — in the clear` lines, n >= 1 |
| 6 | `pack_contents_go_to_stderr_and_stdout_stays_the_blob` | `:239` `want "packed:   1 record\n          record 0: free text (text:), 13 bytes — in the clear\ndigest:   "` | that text on stderr; stdout is a container `show` reads (exit 0) and holds no `packed:` |
| 7 | `show_counts_and_names_records_without_the_secret` | `:256` `want "packed:   2 records\n          record 0: BIP-39 seed phrase, 24 words — in the clear\n          record 1: BIP-39 seed phrase, 12 w...` | pack text as quoted; `show` stdout ends `records:  2\nsecret record 0: BIP-39 seed phrase, 24 words — not shown\nsecret record 1: BIP-39 seed phrase, 12 words — not shown\n`; `abandon` absent from all output |
| 8 | `show_on_a_sealed_container_says_what_it_cannot_list` | `:275` `want "records:  1 in the clear; the sealed section's records cannot be counted or named without the passphrase\npublic record 0: free te...` | `show` stdout ends with that line then `public record 0: free text\n` |
| 9 | `the_contents_list_prints_only_after_a_successful_write` | passes on base (negative pin: `--out` into a missing directory fails and prints no `packed:`) | still passes |

Test data: BIP-39 public vectors (`abandon x11 about`, `abandon x23 art`, `legal winner ... yellow`), the
constellation `ms1` `argv_secret_guard.rs:52` uses, and fixtures copied from `sysw_cli.rs`, `sysw_composer_cli.rs`,
`sysw_pack_preimage.rs`; the mr1 string and the descriptor are read from `design/vectors/sysw_mr_v1_vectors.json`
(`single-card`) and `crates/me-cli/testdata/descriptor_seam_vectors.json` (`promotion/01-bare-xpub`).

## 8. Scratch GREEN (prototype applied to `c7a1fd62`, then removed)

    cargo nextest run --locked --workspace --build-jobs 6 -j 6 --no-fail-fast
    Summary [  35.556s] 1065 tests run: 1065 passed, 2 skipped
    cargo clippy --locked --workspace --all-targets -- -D warnings   -> rc 0
    cargo fmt --all -- --check                                        -> rc 0

Before the two test changes of §9 the same run was `1065 tests run: 1063 passed, 2 failed`, the two being §9's.
`go` was not on PATH; no Go oracle failed in this run. The repo's build gate (`C/scripts/build-gate.sh`) was not run:
this branch carries a document and a patch file only.

## 9. Tests

- New: `crates/me-cli/tests/sysw_pack_contents.rs`, the nine tests of §7 (proto patch).
- Changed (they fail with the fix, measured):
  - `sysw_cli.rs` `show_names_every_record_it_holds_including_the_ones_it_will_not_print` (`:501`): its
    `stdout.contains("BIP-39 mnemonic")` (`:516`) becomes
    `stdout.contains("secret record 1: BIP-39 seed phrase, 12 words — not shown")` (index 1: under
    `--no-passphrase` the secret record follows the public `text:` record in the container; §2.4).
  - `sysw_cli.rs` `the_descriptor_show_block_leaves_every_other_container_byte_identical` (`:2748`): its golden
    `crates/me-cli/testdata/show_public_records_pre_s2.txt` moves a second time, deliberately: one `records:  <n>`
    line after each `identity:` (n = 2, 3, 2, 6, 1) and `secret record 0: BIP-39 mnemonic — not shown` becomes
    `secret record 0: BIP-39 seed phrase, 12 words — not shown`. Its doc comment (`:2722-2746`, "The capture moved
    once, deliberately, for F-598") gains one paragraph, after the one ending "Every future perturbation still goes red.": "It moved again for FIX_me_pack_contents (2026-12-08), so the F-598 paragraph's "stayed byte-identical" no longer holds: a
    `records:` line after each `identity:`, and the mnemonic line names its word count."
- Unchanged and passing: every other test of the workspace (1065 of 1065 with the fix).
- Order: RED commit = the new test file (after `cargo fmt`); GREEN commit = §4 code, the two §9 test changes and the
  golden, §5 spec paragraph, `cargo fmt`.

## 10. Review class

Class **A** by judgement: holder-facing output on the secret-handling path (pack's stderr and show's stdout name
the kinds and sizes of secret records; the rule "never a word, character, hash or byte" is what review checks).
Review: an Opus slice on `record_summary` (every class arm; nothing derived from a secret beyond word count and
`ms1` character count; the placement agrees with `split`), plus a Sonnet static read of the texts against §2.2.

## 11. Proposed WORDING_REVIEW rows (master list mnemonic-refugium `design/WORDING_REVIEW.md`; listed here, direct-pushed by the coordinator)

Section heading: `### FIX_me_pack_contents, me (6 wordings, MPC-W1..W6; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)`

- **MPC-W1** (me `sysw pack`, stderr, after a successful write; source: FIX_me_pack_contents §2.2; status: DECIDED by the author, 2026-12-08): > "packed:   <n> record" / "packed:   <n> records"
- **MPC-W2** (me `sysw pack`, stderr, one per record; source: §2.2; status: DECIDED by the author, 2026-12-08): > "          record <i>: <summary> — sealed" / "— in the clear"
- **MPC-W3** (me `sysw pack` and `sysw show`, the summaries; source: §2.2 table; status: DECIDED by the author, 2026-12-08): > "BIP-39 seed phrase, <w> words", "codex32 secret (ms1), <c> characters", "passphrase (pass:)", "hashlock preimage plate (ms1)", "hashlock phrase (phrase:)", "free text (text:), <b> bytes", "descriptor", "md1 string", "mk1 string", "mt1 chunk", "mr1 string", "raw transaction (tx:), <b> bytes", "cosigner key (key:)", "<kind> hashlock (hash:)", "pack time (now:)"
- **MPC-W4** (me `sysw show`, stdout, cleartext container; source: §3.1; status: DECIDED by the author, 2026-12-08): > "records:  <n>"
- **MPC-W5** (me `sysw show`, stdout, sealed container; source: §3.1, BRIAN?-1 default; status: DECIDED by the author, 2026-12-08): > "records:  <n> in the clear; the sealed section's records cannot be counted or named without the passphrase"
- **MPC-W6** (me `sysw show`, stdout, a secret record in a cleartext container; source: §3.2; status: DECIDED by the author, 2026-12-08): > "secret record <i>: <summary> — not shown"

## 12. FOLLOWUPS (listed here; direct-pushed after the PR merges)

    - [me-sysw-24-word-two-readings-notice] status=wontfix@brian-2026-12-08 grade=I kind=funds owner=me-release filed=2026-12-08 src=coordinator/agent-reports/architect-me-residue-24word-1208.md#open-questions repo=mnemonic-engrave :: a 24-word phrase record whose 12-word halves are both valid phrases is packed as one record with no notice (2026-12-08: no notice; Brian chose listing the pack's contents instead, so pack's stderr shows one 24-word seed phrase or two 12-word seed phrases; design/FIX_me_pack_contents.md)
    - [me-sysw-show-sealed-contents] status=open grade=M kind=ux owner=me-release filed=2026-12-08 src=design/FIX_me_pack_contents.md#33 repo=mnemonic-engrave :: me sysw show cannot count or name a sealed container's sealed records (they are inside the ciphertext and show takes no passphrase); the 12-08 ruling asked for count and kinds; Brian 2026-12-08 chose A (say so, built) and will revisit; B (show --passphrase-ask) and C (public manifest) are the open alternatives
    - [me-sysw-ct-len-discloses-secret-length] status=open grade=M kind=secret owner=none filed=2026-12-08 src=design/FIX_me_pack_contents.md#33 repo=mnemonic-engrave :: a sealed container's header ct_len equals the sealed plaintext's exact byte length (93 for one 12-word BIP-39 phrase), so anyone holding the file learns the joined length of its secret records, a few bits about the words; padding the plaintext is a wire and device change

The first line closes the open item by ruling; the second exists only if BRIAN?-1 keeps the default (drop it if B or
C is ruled and built in this PR); the third is a pre-existing property this FIX found, not caused (kind=secret: it
also needs a `coordinator/status/secret-criticals.md` row).

## 13. Points this document decides that the ruling does not literally state (DECIDED)

1. A per-record list after a count line, not a prose summary ("one 24 word seed phrase packed"): it reads the same
   for one kind and for many, and it numbers records the way pack's other messages do.
2. "seed phrase" (Brian's word) in the new texts; the sealing paragraph keeps the class name `BIP-39 mnemonic`
   (unchanged texts, unchanged tests).
3. Sizes: word count for a phrase, characters for `ms1`, bytes for `text:` and `tx:`; none for `pass:`, `phrase:`
   or a preimage plate (a length there narrows a guess, or is fixed).
4. The list prints after the write, before `digest:` (F-605), and is computed after `--as` and the `now:` append.
5. `show`'s public per-record lines are unchanged; only the count line and the secret lines change.
