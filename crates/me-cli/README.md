# mnemonic-engrave (`me`)

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

A host-side CLI that bridges the **m-format constellation** onto a [SeedHammer II](https://seedhammer.com) engraving machine. `me sysw pack` builds the payload the machine engraves from flash; with no subcommand, `me` turns one **public** string — [`md1`](https://github.com/bg002h/descriptor-mnemonic) (wallet descriptor / policy), [`mk1`](https://github.com/bg002h/mnemonic-key) (xpubs) or [`mt1`](https://github.com/bg002h/mnemonic-transaction) (a signed transaction) — into an NFC NDEF Text payload the device can scan, and **refuses** the secret [`ms1`](https://github.com/bg002h/mnemonic-secret) so seed entropy never travels over RF.

> **Status:** the converter and the `bundle`, `sysw` (`pack`, `show`, `wipe`), `seal` and `hash` subcommands ship in this crate (see `me --help`); the SeedHammer firmware that reads its payloads is developed in the [fork](https://github.com/bg002h/seedhammer). No released firmware supports the new `md1` and `mr1` cards yet. It cannot read the `md1` cards, and it does not refuse the `mr1` cards but counts each chunk of a split card as a separate card, so do not load new `mr1` cards on it: see [`CHANGELOG.md`](CHANGELOG.md). See the [project repo](https://github.com/bg002h/mnemonic-engrave) for the full design and status.

## What it does

- `md1` / `mk1` / `mt1` (public) → validate (via the `md-codec`/`mk-codec`/`mt-codec` BCH checksums) → emit a TLV-wrapped NDEF Text record → write to an NFC tag / push from a phone → SeedHammer II scans → engrave.
- `ms1` (secret) → **refused** over NFC; type it on the air-gapped device (Backup Wallet > Input Seed > M*1 STRING).

Validation is **per-string** (a single chunk of a multi-chunk card validates on its own) and **pristine-only** — a string that needed BCH error-correction is rejected rather than engraved.

## Usage

```sh
# Validate an md1/mk1 string from stdin and emit the NDEF bytes:
echo "md1pqqgqpsqw3qj3kpgceney" | me --hex            # hex to stdout
echo "mk1…"                     | me --out wallet.ndef # raw NDEF to a file
echo "md1…"                     | me --hex --echo      # also echo the validated string to stderr

# ms1 is refused (exit 2: not a public string), with on-device-entry guidance:
echo "ms1…"                     | me --stdout
```

Input is read from **stdin** (or `--in <file>`) — never a positional argument, so a secret can't leak into `ps`/shell history. NDEF bytes go to stdout (`--stdout` / `--hex` / `--base64`) or `--out <file>`; all human-readable text goes to **stderr**. Exit codes: see the legend at the end of `me --help`.

## License

MIT OR Unlicense.
