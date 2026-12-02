# DESIGN — `me ndef` and `me gui-schema` (GUI tabs spec §3.2, §6)

Source: mnemonic-gui `design/SPEC_gui_mr_mt_me_tabs.md` §3.2, §4.1, §6, with
Brian's 2026-12-02 rulings C (the converter gets a verb) and E (`gui-schema` is
hidden). This note records what was built in `crates/me-cli` and why; it is
not a spec and decides nothing a holder sees beyond the two verbs below.

## `me ndef`

`me ndef` is the converter's verb and bare `me` stays its alias. The two
spellings share one code path: before parsing, `run()` drops the `ndef` word
from argv (`ndef_alias_argv`) and parses what is left as bare `me`. So every
converter flag (`--in`, `--out`, `--stdout`, `--hex`, `--base64`, `--echo`,
`--allow-world-readable`) means the same after either spelling, including
clap's own conflicts and usage errors, and converter options typed before the
verb (`me --hex ndef`) are honoured as they are for bare `me`.

- The `Ndef` variant of `Command` exists so `me --help` lists the verb and
  `me ndef --help` prints its page, and so `gui-schema` sees it. It declares
  the same seven flags with the same help text and conflicts as the root.
  `tests/ndef_verb.rs` compares the two help pages' option sets and runs the
  same arguments through both spellings, comparing exit code, stdout, stderr
  and written files.
- The rewrite happens only when every token after `ndef` is a `--long` option
  (or the value of `--in`/`--out`). `me ndef bundle` is therefore a usage error
  (64), never `me bundle`; a `-h`/`--help` is left to clap, which prints the
  verb's own page.
- The pre-parser argv guard still runs first on the original argv, and
  `argv_surface` now names `me ndef` in its purge recipe.
- `me ndef` reads stdin by default; the schema marks it `stdin_secret` because
  the input may be an `mt1` string (bearer).

## `me gui-schema` (hidden)

`#[command(name = "gui-schema", hide = true)]`: not in `me --help`, not in any
manual verb list, not a verb a person runs. It prints one line of JSON from
`Cli::command()`; the builder is `src/gui_schema.rs`.

Shape: md's builder (`cli`, `subcommands[].{name,flags,positionals}`; kinds
`boolean`/`number`/`dropdown`/`path`/`text`) plus the toolkit's v5 fields:

| field | where | meaning |
| --- | --- | --- |
| `"version": 5` | envelope | the toolkit's current emission |
| `default_value` | flag | clap default, a number for `number`, a string otherwise; omitted when none or boolean |
| `global` | flag | `true` only for a root `global = true` arg (none in `me` today; the builder and a unit test keep the path honest) |
| `secret` | flag, positional | `true` when the value is a secret; omitted when false |
| `stdin_secret` | subcommand | `true` when the verb reads a secret from stdin by default with no `-` positional in clap |
| `conditional_rules` | subcommand | always `[]` |

- **Nested verbs** are flattened with a hyphen at any depth: `sysw pack` is
  `sysw-pack`, `sysw-wipe`, `sysw-show`; `sysw` itself has no entry. (The GUI
  adds `sysw` to its `NESTED_PARENTS` to un-flatten.)
- **Visible verbs:** `bundle`, `hash`, `ndef`, `seal`, `sysw-pack`,
  `sysw-show`, `sysw-wipe`. `gui-schema` and `help` never appear. The GUI tab
  does not show `hash` (spec §3.2); the schema still lists it, being a visible
  verb. Hidden args are skipped, as in md.
- **`CLI_ONLY_FLAGS`**: `(sysw-pack, passphrase_ask)`. `--passphrase-ask`
  reads the terminal (`rpassword`), which a GUI does not have. It is not
  emitted. `--passphrase-words` and `--no-passphrase` stay. After CLI-10 the
  three rename to `--seal-passphrase-*`; the table is keyed by clap arg id, so
  the rename edits it in the same change.
- **Secrets are tabled, not guessed.** `SECRET_FLAGS` is empty: `me` takes
  seeds, passphrases and bearer records only on stdin, `--in FILE`, or as
  positionals, never in a value flag (`--in` is a path and is never secret;
  `--seal-secret` and `--allow-argv-secret` are booleans that carry no value).
  `SECRET_POSITIONALS` is `seal payload` and `sysw-pack records`;
  `STDIN_SECRET_VERBS` is `ndef`, `seal`, `sysw-pack`. `hash records` is public
  only and `sysw-show file` is a path. A test fails if a non-boolean,
  non-number flag whose name looks secret (`seed`, `secret`, `pass`, `phrase`,
  `mnemonic`, `key`, `preimage`) is not marked, and the same test fails if any
  flag is marked, so adding a secret flag is a deliberate edit of that test.
- **What the schema does not say:** `seal --out` is optional in clap (the
  converter's `--out` may precede `seal`; `apply_root_options` enforces it
  afterwards), so it is `required: false` here. The GUI form requires it
  (spec §3.2, binary output goes to a file).

## Not changed

- The hidden positional `-` that spec §6 says the builders emit does not exist
  in `me`: its stdin reading is by default, which is what `stdin_secret` is for.
  md's builder skips hidden args, and so does this one; `me` has none to emit.
- No exit-status line is added to `me ndef --help`: it inherits the root legend
  that bare `me --help` already prints. (R11's per-verb line is a follow-up if
  Brian wants it.)
