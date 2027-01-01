# Mnemonic Engrave (`me`)

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

Bridges the m-format constellation onto a [SeedHammer II](https://seedhammer.com) engraving machine. `me sysw pack` builds the payload the machine engraves from flash (wallet backups, `mt1` transaction strings, `tx:` records); with no subcommand, `me` turns one **public** string — [`md1`](https://github.com/bg002h/descriptor-mnemonic) (wallet descriptor / policy), [`mk1`](https://github.com/bg002h/mnemonic-key) (xpubs) or [`mt1`](https://github.com/bg002h/mnemonic-transaction) (a signed transaction) — into an NFC NDEF payload the device can scan, and **refuses** the secret [`ms1`](https://github.com/bg002h/mnemonic-secret) so seed entropy never travels over RF.

> **Status: `me` 0.20.0 (latest release `v0.20.0`). No released SeedHammer II firmware supports the new `md1` and `mr1` cards yet: see `crates/me-cli/CHANGELOG.md`.**
> The host-side converter validates a constellation string with the sibling
> codecs and emits a TLV-wrapped NDEF Text record for `md1`/`mk1`/`mt1`; `ms1` is
> refused over RF (enter it by hand on the device: Backup Wallet > Input Seed > M*1 STRING,
> or deliver it through the encrypted sealed-payload path below). The SeedHammer
> firmware is developed in the fork, together with the encrypted sealed-payload
> delivery path. Its latest release, `fork-v0.0.0-bgcfe57cd`, reads `mk1` and
> `mt1` strings and most `md1` cards of earlier releases. It does not read the
> new `md1` cards; do not load new `mr1` cards on it. See
> [`design/SPEC_seedhammer_engrave.md`](design/SPEC_seedhammer_engrave.md) for
> the full, architect-reviewed design and
> [`design/FOLLOWUPS.md`](design/FOLLOWUPS.md) for open items.
>
> **If you intend to engrave a real seed via the encrypted sealed-payload path,
> read [Security limitation](#security-limitation--the-sealed-payload-wipe-is-incomplete)
> first — the wipe is incomplete and can be prevented from running.**

## Security limitation — the sealed-payload wipe is INCOMPLETE

**If you use the encrypted sealed-payload path to engrave a real seed, the
machine does not erase every copy of it, and under some conditions does not
erase anything at all.** This is a known, open, documented state of the build,
not a theory. Read this before you put a seed you care about into it.

The design intends that a decrypted secret is wiped as soon as its plate is cut
or skipped, with a 3-minute idle timer as a backstop. In the current build:

- **Not every copy is wiped.** The wipe removes the secret *record*. Getting a
  record onto a plate makes further copies — on the mnemonic engrave path, in
  the key-derivation working state, in the word-splitting and keyboard buffers,
  and in the uppercased string the plate's QR is built from. Those are not
  wiped.
- **~12 KB across ~74 small objects survives every wipe and is still
  unidentified** — down from ~35 KB / ~81 objects, which is what this said
  before the residue was measured on 2026-08-11. **No secret was found in any
  of it.** Six heap dumps per run were scanned for four canaries, with paired
  controls proving the search finds a secret when one is present; each secret
  scored at its own live instant and **zero at every post-wipe dump**. Of the
  original figure, 23 KB is now named and benign (a write-only display mask,
  the warning frame's text buffers, the drawer's stacks), and ~13.5 KB was
  never residue at all — the probe took its baseline before the machine's first
  frame. **Caveat, and it is not a small one: this was measured on host Go, not
  on the device's TinyGo build, whose GC scans stacks conservatively and can
  therefore retain what host Go frees.** It cannot un-zero an erased buffer,
  but the device figure is unmeasured.
- **The idle wipe could be held off forever — FIXED 2026-08-11, and narrowed
  rather than eliminated.** The idle clock used to be refreshed by **any** input
  event, including one that resolved to no actual input, so a touch panel
  reporting spurious readings (protective film, moisture, debris, driver noise)
  kept the machine permanently non-idle: **no countdown, no wipe, and no
  indication that either was skipped**. Measured at the time: 100,000 spurious
  polls over ~1000 s produced zero warnings and zero wipes, against a control
  that warned at 3:00. That experiment is now a committed regression test.
  The clock is refreshed only by *effective* input — a contact-state change, a
  rune, or a button. **What remains:** a panel whose contact repeatedly crosses
  the detection threshold still produces genuine edges, and those still count.
  Closing that needs a plausibility bound, which wants a bench capture of the
  real touch stream under a film rather than a guessed constant. **Practical
  advice is unchanged: take the protective film off.** With it on, the panel is
  unusable as input regardless; the fix only ensures the machine wipes instead
  of holding a seed forever.

**What actually protects you, therefore, is physical custody — not the wipe.**
This device is deliberately debuggable: `debug enable: 1` and
`secure debug enable: 1` are set, and BOOTSEL is not disabled, so anyone holding
the machine can read SRAM over SWD with no passphrase. Treat the wipe as a
convenience. **Power the machine down when you are done, and never leave it
unattended with a session open.**

Tracked as F-88, F-90, F-94, F-103, F-104 and F-109 in
[`design/FOLLOWUPS.md`](design/FOLLOWUPS.md), and stated normatively in
[`design/SPEC_encrypted_payload_delivery.md`](design/SPEC_encrypted_payload_delivery.md)
§2.2 item 16. All are scheduled to a **post-merge polish and hardening** phase
that runs *after* the current tag, by explicit decision — the tag is
`fork-v0.0.0-g<sha>`, which marks a build rather than a product.

### How this got shipped open, recorded plainly

The encrypted-payload feature had a heavy review process: architect loops to
0 Critical / 0 Important on every design document, mutation testing of the test
suites, independent whole-diff execution reviews, and hardware validation on the
real machine. It found and closed real defects — a doubled wipe timer, a
rendered seed left in the frame buffer, plate geometry never zeroed after a cut,
an abandoned job's resume state.

It did not produce a complete wipe, and the specific gaps are worth naming
rather than generalising:

- **§10.2.4's idle wipe was designed in a single top-tier consult**
  ([`design/CONSULT_b2b_idle_timer_design.md`](design/CONSULT_b2b_idle_timer_design.md),
  2026-08-09), and the B2b implementation plan was written against it. Keying
  the timer on the session bracket rather than on a residency predicate was the
  right call and survives. But that design did not define what *idle* means at
  the level the code implements it — the clock is refreshed by raw event
  presence — and that is **F-103**, the defect that lets the wipe silently never
  run. A one-pass consult on a funds-safety control was thin for what it was
  carrying.
- **The same timer shipped a second defect that only hardware found.** The arm
  edge was processed one wakeup late, so the window ran at double its specified
  length — 6:00 instead of 3:00, deterministically. No host test caught it;
  three cycles on the machine did. Fixed.
- **Neither the spec nor the plan ever enumerated which copies of a decrypted
  secret exist.** The wipe was specified against the *record*. The copies made
  downstream of it — engrave path, KDF working state, word-split and keyboard
  buffers, the uppercased QR string — were discovered afterwards, one at a time,
  by review and by measurement. That is **F-88, F-90, F-94, F-104**, and the
  ~12 KB in **F-109** that still has no name.

Those items were found, written down, and then rescheduled rather than fixed,
and the whole-diff review that reads all three phases at once is deliberately
scheduled *after* this release. Review effort is not a substitute for the
remaining work, and this section exists so the gap is visible to anyone using
the build rather than only to whoever reads the follow-up file.

## Install

Take the archive for your computer from the
[releases](https://github.com/bg002h/mnemonic-engrave/releases), check it as
[Verifying releases](#verifying-releases) says, and put the two programs in it, `me`
and `me-preview`, together into one folder of your `PATH`. The macOS programs are not
signed with an Apple certificate: macOS stops them on the first start until you allow
them under System Settings, Privacy & Security. Check the archive first.

From source, with Rust:

```sh
cargo install --locked --git https://github.com/bg002h/mnemonic-engrave --tag v0.20.0 mnemonic-engrave
```

This gives `me` alone. For plate previews build `me-preview` too, with Go, in a checkout
of the same tag: `./scripts/build-preview.sh`, then copy `target/release/me-preview` into
the folder that holds `me`.

## What it does

- `md1` / `mk1` / `mt1` (public) → validate → NDEF Text record → write to an NFC tag / push from a phone → SeedHammer II scans → engrave.
- `ms1` (secret) → refused over NFC; type it on the device (Backup Wallet > Input Seed > M*1 STRING), or deliver it in a sealed payload (below).
- `me bundle`, `me sysw`, `me seal` and `me hash` build and check the payloads written to the machine's flash; see [Subcommands](#subcommands).

Validation is **per-string** (a single chunk of a multi-chunk card validates on its own) and **pristine-only** — a string that needed BCH error-correction is rejected rather than engraved.

## Usage

```sh
# Validate an md1/mk1 string from stdin and emit the NDEF bytes:
echo "md1pqqgqpsqw3qj3kpgceney" | me --hex      # hex to stdout
echo "mk1..."                   | me --out wallet.ndef   # raw NDEF to a file

# ms1 is refused (exit 2: not a public string), with on-device-entry guidance:
echo "ms1..."                   | me --stdout
```

Input is read from **stdin** (or `--in <file>`) — never a positional argument, so a secret can't leak into `ps`/shell history. A file name is not covered: it is saved in shell history, and an output file's name is printed when it is written (an error names a file by its flag), so never put key material in a file's name. NDEF bytes go to stdout (`--stdout` / `--hex` / `--base64`) or `--out <file>`; all human-readable text goes to **stderr**. If an output cannot be written (a full disk), `me` prints `me: cannot write the output: ...` and exits 32, and an existing `--out` file is left as it was; a reader that closes the pipe early only stops the output.

Exit status follows the constellation's shared scheme (the legend ends `me --help`):
0 done; 64 bad command line, nothing ran; 101 internal error; otherwise a sum of
1 a check said no (`sysw pack --expect`), 2 an input is invalid, 8 refused (a
secret on the command line, an unsafe destination, a network mismatch, `--as`
not given), 32 a file, the preview sidecar or the prompt failed.

### Plate previews

`me bundle --preview <DIR>` renders each public plate to an SVG (or PNG, with
`--png`) via the `me-preview` sidecar. For safety the sidecar is discovered
**only alongside the `me` executable** — release archives ship the two together —
and `me` **does not search `$PATH`** for it, so a `me-preview` planted on `$PATH`
can never be handed your public payload or write into the preview directory. For a
non-standard install, point at the sidecar explicitly:

```sh
mkdir plates
ME_PREVIEW_BIN=/path/to/me-preview me bundle --preview ./plates
```

`me` does not make the folder, and refuses one that already holds plates.

If no sidecar is found, previews are skipped (a note is printed) and the manifest
is still emitted. A set-but-missing `ME_PREVIEW_BIN` is a hard error (exit 32). A `--manifest` that is one of the plate previews is refused (exit 8).

`me-preview render --format svg --out FILE`, run by hand, only creates files and
has no `--replace`: a file or a link already at `FILE` is refused with exit 1 and
left as it is. `--out -` writes to stdout.

## Subcommands

`me --help` and `me <subcommand> --help` are the full reference; this is the
map.

`me bundle` and `me sysw pack` compare the coin type of a written key path (`0h`
mainnet, `1h` test network) with the key beside it (xpub or tpub). Where they
disagree nothing is written (exit 8) unless `--accept-coin-type-mismatch` is
given; the key and the path are kept as written. If the wallet already exists,
first look up its key and path in the wallet's own software; use the flag only
when that shows the same key at the same path, because another path is another
wallet. `me bundle` also refuses mk1 cards of both networks in one set, and no
flag lifts that.

If the device says a key is for the wrong network, check the intended wallet
network and path. Export the key again from its signer on that network, at
the path the wallet has for that key (its coin type is `0'` on mainnet and `1'`
on a test network, unless the wallet was made otherwise). For a device-made plate, use Multisig Build with the original
seed and path. Verify the replacement against the wallet before retiring
the old plate.

`me bundle` calls only a set that `md` seats a backup: every key of a key-less md1
has its mk1 card with the same path and, where the md1 names a fingerprint, the
same fingerprint, and no card stays over. An md1 that carries all its keys needs
no mk1 card, but each one given must hold one of those keys at its path.

- Cards that conflict (a wrong path or fingerprint, a card of another wallet, two
  for one key) are refused (exit 8): it names the card and both paths, and writes
  nothing; no flag lifts that. So is an md1 whose keys' order no card can tell, also with no mk1 card.
- Cards that only lack others, such as the wallet card with one co-signer's own
  key card, are planned (exit 0). The first line then names each key without a
  card and says that these plates alone cannot restore the wallet. An md1 with
  only some of its keys is such a set too, whatever mk1 cards are with it.
- Two or more different md1 cards are refused (exit 8, no flag): the cards cannot
  show which key card is of which wallet. Run `me bundle` once for each md1 card,
  with that wallet's own mk1 cards.

For a backup it prints on stderr what `md address --from-mk1` says about the cards.
With a key-less md1: the id of the wallet that the keys make and which key cards
name it, each key card that names no wallet or another one, address 0 to compare
with the wallet software (and address 1 when no key card names a wallet, or one
names another one), and a spend path that needs no key or could not be checked.
Where key cards name a wallet and none of them names the one these keys make,
nothing is written (exit 8, no flag). With an md1 that carries all its keys there is
no wallet line and no address: only each mk1 card given that names no wallet or
another one, and the spend-path warnings.

`me sysw pack --expect descriptor,cosigner` has the same rules, and refuses cards
that lack others too. Without that claim, `me sysw pack` prints one warning for cards
that conflict, and packs. It packs the cards of several wallets too, and says once
that their key cards were not compared.

- **`me bundle`** reads a wallet backup's public `md1`/`mk1` strings (stdin or
  `--in`), validates every one, and prints a plate manifest (JSON, stdout or
  `--manifest <FILE>`) and a checklist. `--preview <DIR>` renders the plates
  (above). It refuses `ms1` and `mt1`, and warns when it gets key cards with no
  policy card (`md1`).
- **`me sysw pack`** builds a **systemwide** container, the flash image the
  device engraves a transaction or a wallet backup from. Records come from
  `--in`, stdin (so `mt encode … | me sysw pack` works) or argv (a public
  channel: a `tx:` record or secret material there is refused unless
  `--allow-argv-secret`). A record is a BIP-39 mnemonic, an
  `md1`/`mk1`/`mr1`/`ms1`/`mt1` string, or a prefixed hex record: `tx:` (from
  `mt encode --qr`, engraved as QR plates), `text:`, `pass:`, and the Wallet
  Policy composer's `key:`, `hash:` and `now:`. A wallet descriptor needs
  `--as descriptor|md1`; `me` prints the wallet it read from it, with its first two
  receive addresses (one, for a wallet with no wildcard) to compare with the wallet
  software before you engrave. A `text:` record may hold only printable ASCII and
  line feeds: the device's plate fonts draw no other character. An empty one, or
  one of only spaces and line breaks, is refused. Free text is never encrypted,
  whatever it says and also in a sealed payload. Sealing is decided by content and printed on stderr:
  a payload holding secret material is encrypted under a generated passphrase
  (`--passphrase-words N`, `--passphrase-ask`) unless `--no-passphrase`; one
  with none is written in cleartext. The generated passphrase is printed once, on stderr, for you to write down; anything that records `me`'s stderr records it too. A hashlock preimage (`ms1` kind 0x03 or a
  `phrase:` record) needs `--pack-preimage`, and a phrase that looks like a hex
  digest stops unless `--phrase-looks-like-digest-ok`. A `pass:` record holds
  1 to 100 printable ASCII characters; one that begins or ends with a space is
  refused unless `--passphrase-exact`. `--expect <KINDS>`
  refuses a container missing a kind; `--region` pads it to the full
  65,536-byte region written at `0x10D00000`. Output goes to stdout or
  `--out <FILE>`.
- **`me sysw show <FILE>`** prints what a container holds, and its digest.
- **`me sysw wipe`** emits a full-region (65,536-byte) overwrite image to
  stdout or `--out <FILE>`; `--fill random|zeros|ones` (default `random`).
- **`me seal`** encrypts records for the **Sealed Payload** path, a separate
  container in a different flash region from `sysw`. It writes a UF2 to the
  required `--out` (created 0600) and prints a generated passphrase on
  stderr; there is no way to supply your own. Encrypting seed material needs
  `--seal-secret`; `--plaintext` records ride in the clear. A card that lacks a
  string is refused, and the missing strings are named.
- **`me hash`** re-derives the public-data hash (spec §6.6) from your public
  records (`--sealed` or `--unsealed`), so you can compare it with what the
  device displays without the passphrase or the original file. It is for a
  `me seal` payload; for a `sysw` payload, use `me sysw show`.

`me` is built on `crates/mnemonic-io-lib`, the shared IO and safety mechanism
(private-file writes, stdout permission checks) that `mt` (by git rev of this repo) and `mnemonic` (from
crates.io) also take; each binary keeps its own policy.

## Verifying releases

Release archives (`mnemonic-engrave-<tag>-<os>-<arch>.tar.gz` / `.zip`) bundle
`me` + the `me-preview` sidecar and are published with a `SHA256SUMS` file that
is [minisign](https://jedisct1.github.io/minisign/)-signed (`SHA256SUMS.minisig`).
The signing public key is pinned here (newer archives also hold a copy,
`minisign.pub`):

```
untrusted comment: minisign public key EF2B8D34D8409754
RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
```

To verify a download:

```sh
# 1. Verify the checksum file's signature against the pinned public key:
minisign -Vm SHA256SUMS -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5

#    Its line "Trusted comment" must name the version you downloaded, as in
#    "mnemonic-engrave v0.20.0 SHA256SUMS".

# 2. Verify the binaries against the now-trusted checksums:
sha256sum -c SHA256SUMS --ignore-missing
```

Releases up to and including **v0.12.0** were signed with the retired key `CA39ECB257009A0F` (rotated 2026-09-26); verify those with
`-P RWQPmgBXsuw5yi8W0SfDr8KF+IqY/Z5U2p724emSODS1UPfJBP3agbKW`.

Take the key from this page, as in step 1, and not from the `minisign.pub` that
came with the download: a false archive can bring its own key. Key rotation is an explicit, auditable change to this section.

**Supported platforms:** linux `amd64`/`arm64`, macOS `amd64`/`arm64`,
windows `amd64`. Linux also gets static musl archives
(`mnemonic-engrave-<tag>-linux-musl-{amd64,arm64}.tar.gz`) for Alpine and
minimal or air-gapped boxes; their `me-preview` is the same pure-Go linux
build. **windows/arm64 is not supported** (no GitHub-hosted runner;
cross-MSVC is impractical).

## The constellation

- [`md-codec`](https://github.com/bg002h/descriptor-mnemonic) — wallet descriptors / policies (`md1`).
- [`mk-codec`](https://github.com/bg002h/mnemonic-key) — xpubs (`mk1`).
- [`ms-codec`](https://github.com/bg002h/mnemonic-secret) — secret entropy (`ms1`, BIP-93 codex32).
- **`mnemonic-engrave`** (this repo) — engrave the bundle onto SeedHammer II.

## Custom firmware tooling

`scripts/` also carries the tooling for running self-built firmware on a retail
SeedHammer II — `pico2-bootkey-rehearsal.sh` (rehearsal phases plus read-only
device checks) and `sign-firmware.sh` (signs a UF2 and proves the signature
offline before it reaches hardware), with a hardware-free regression harness in
`scripts/test/`.

The **procedure** those scripts implement is documented in the firmware fork:
[bg002h/seedhammer → `docs/custom-firmware.md`](https://github.com/bg002h/seedhammer/blob/main/docs/custom-firmware.md).
It burns your own boot key into an OTP slot and is **irreversible** — read it
before running anything here.

## License

Dual-licensed, at your option, under either the [MIT License](LICENSE) or the
[Unlicense](UNLICENSE) public-domain dedication — SPDX `MIT OR Unlicense`. Use
the Unlicense for maximal freedom, or MIT where a public-domain dedication
isn't accepted.
