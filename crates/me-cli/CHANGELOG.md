# Changelog

All notable changes to `mnemonic-engrave` (`me`) are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.20.0] - 2027-01-01

- Pins: md-codec 0.56.0, mk-codec 0.10.0 and ms-codec 0.12.1. The wrong-length refusal of `me seal` now lists all
  allowed lengths: `outside allowed lengths [...]` instead of `outside v0.1 set [...]`.
- The refusal of a `pass:` record with a space at an end now says that `--passphrase-exact` is needed every time the
  passphrase is read: the programs that read it remove such a space without the flag.
- In the offline comparison harness, compare only receive addresses for explicit /0/* templates and flag unexpected device change lists.
- Test the permission readback on ordinary and payload writes, with a wipe image as the negative control.
- For a descriptor fixed to /1/*, pack and show ask you to compare the addresses under that path.
- When only key cards are supplied, report two cards that name different wallets before the missing-policy warning.
- When packing several policy cards, identify any card with an unspendable multisig key count by its first record.

## [0.19.0] - 2026-12-31

- **`md1` cards with keys have a new form, which holds the parent fingerprint of each key.** `me` does not read such cards
  made by earlier releases of `md` and `mnemonic`: make them again. Earlier releases of `me` refuse the new ones.
- `me bundle`, `me hash`, `me sysw pack --expect cosigner` and `me seal --plaintext` read key cards (`mk1`) whose path is in the short form. Earlier releases refuse such a card there. `me sysw pack` without `--expect cosigner` packed it with a warning that it could not be decoded, and `me sysw show` listed it as unconfirmed; both now decode it. A SeedHammer needs firmware that knows the short form before it can read such a card.
- Refused now by `me bundle`, `me hash`, `me sysw pack --expect cosigner` and `me seal --plaintext`: an `mk1` card with a path of the 14 standard ones written out, a number written in more bytes than it needs, a string without content, or a key that breaks a BIP 32 rule. `me sysw pack` without `--expect cosigner` packs it with that warning, and `me sysw show` lists it as unconfirmed. `mk` and `mnemonic` never made one of version 1.
- The position of a wrong character in an `mk1` string is now counted from 1, after `mk1`.
- **`sh2-flash -p -b` keeps the signed image.** A picked version was built in a temporary folder that is removed at
  exit, with the signed image in it, so the printed `flash it later with:` command named no file. The image is now moved
  into the fork's folder first.
- `sh2-flash` flashes only an image that carries your own boot key: one signed by another key is refused. An older signed
  file, or `OUT` in the environment, is no longer flashed in place of the image just signed. `sh2-flash` and
  `sign-firmware.sh` need no `xxd`.
- The boot-key guides: a stronger form for the encrypted copy of the key, how to check and restore that copy, that the
  working key is to be kept, and the board's serial number in every command that writes OTP, compared with the CHIPID.
- The README says that this software is not version 1 yet, and how to install it. The README and `VERIFY.txt` say to read
  the signature's trusted comment and to take the public key from the README.

### Added

- **`me sysw pack --parent <FILE>`**, for a payment that spends a pay-to-anchor output. That input is empty and needs no
  signature, which looks like an input that nobody signed. The file holds the transaction that made the output, in hex, signed or
  not. Its bytes hash to the id that the input names, so they prove what the input spends. `me` packs them without witnesses as a
  `parent:` record, and the SeedHammer checks the hash again. No plate is cut from it. The record can also be given among the
  others. A parent that proves no empty input of the payload is refused (exit 2), and an `--out` that is a `--parent` file is too (exit 8). `me` warns of a parent that is perhaps not signed. `me sysw show` names the proven input.

### Changed

- **The set number of an `mt1` set covers the signatures**: it is taken from the wtxid, not the txid (mt-codec 0.6.0). A set in
  which a signature was put right into a wrong one does not confirm, nor does a mixture of two signings of one payment, nor do
  the strings that `mt` 0.6.0 and earlier made. `me sysw pack` refuses such a set; `me sysw show` says `FAULTY`. Make old strings again with a newer `mt`.

### Removed

- `--allow-unsigned-inputs` of `me sysw pack`. For a payment that spends a pay-to-anchor output, `--parent` takes its place.

### Refused now that passed before

- **`me sysw pack` refuses an `mt1` set that is not one signed transaction** (exit 2, nothing written): a string missing, two
  copies of a string that differ, strings of different signings, or an input that is not fully signed. It packed them with a
  warning, and the SeedHammer cut a warning legend. A plate is cut only if it can be broadcast once its time lock has passed. The
  two exits of an unsigned transaction are 2 now, not 8. `me sysw show` still shows such a set in a payload of an older `me`.
- **A wallet in which two keys give one public key at the same address is refused, whatever the steps below the keys** (exit 2,
  nothing written). Whoever holds that key holds two of the seats. `me sysw pack --as descriptor` and `--as md1` took the key of
  `X/5` at `/*` beside `X/5/*`, and `X/<0;1>` beside `X/*`. `me sysw pack`, `me seal`, `me bundle` and `me hash` took an `md1`
  card of this kind that another program had made. `me sysw show` still shows a payload with such a card and names the fault.
  Key cards (`mk1`) that give one key in an `md1` card without keys are no backup: `me bundle` refuses them (exit 8), and
  `me sysw pack` too with `--expect descriptor,cosigner`; without it, it warns. One person may hold several keys of a wallet, as
  before: accounts of one seed, and one key at `<0;1>` and at `<2;3>`, are different keys.
- `me sysw pack --as md1` refuses a wallet with one extended public key at two branches, as `<0;1>/*` and `<2;3>/*`: the wallet
  is good, but `md` restores no wallet from such a card. For a `sortedmulti`, `--as descriptor` takes it. An `md1` card of this
  kind, or one that uses a key in more than one place, is no backup: `me bundle`, `me sysw pack`, `me seal` and `me hash`
  refuse it, and `me sysw show` names the fault.
- `me sysw pack`: a nested segwit input without its witness (P2SH-P2WPKH, P2SH-P2WSH) is not fully signed, in a `tx:`
  record or an `mt1` set; it was called signed. `me sysw show` marks it.
- `me sysw pack`: a multisig input with fewer signatures than its script asks for (what Bitcoin Core writes when it has
  too few keys for the input) is not fully signed; it was called signed. So is an input whose scriptSig or witness holds
  only empty items, and one whose scriptSig or witness holds its script alone: Bitcoin Core writes that for a timelock whose
  sequence number is not set, and for a script it has not all the keys for. The rule is that of `mt encode`: no item shaped
  like a signature, where one can stand, is no signature. An input that needs none (a timelock or a preimage alone) is
  refused too; for the spend of a pay-to-anchor output there is `--parent`.
- `me sysw pack` reads from the script itself what an input needs: it runs the script of a P2SH, P2WSH or taproot leaf input on
  the items beside it, as Bitcoin Core does. An input that lacks one signature of a `thresh`, of a choice between multisigs or
  of taproot's `multi_a` was called signed and is refused now; so is one with an item too many or too few, or with something
  else in place of a signature, and one whose script is missing or checks no signature. No signature is verified, and a
  timelock counts as met.
- A setup file (Coldcard, BlueWallet, Sparrow, Nunchuk) in which the path of a cosigner is not as long as its key is deep is
  refused, and so is one whose key at depth 1 holds another path or another master fingerprint. Such a path stands above the
  wrong key.
- `me` lists the path of each key when the keys of a wallet do not all have one path, or when a path does not end as its key
  does. Compare them with your wallet before you engrave. A setup file that a Coldcard itself exported for P2SH has no `Format:`
  line and is read, when every key is an `xpub` or `tpub` at `m/45'`.
- `me sysw show` no longer says `raw signed transaction` when an input does not say how many signatures it needs, because its
  script is in the coin (a bare multisig): it says `NOT CHECKED whether it is fully signed`. `me sysw pack` still takes such a
  transaction, with the warning it had.
- `me sysw pack` and `me sysw wipe` print the command that loads the file they wrote. Unless the image fills the region
  (`--region`), `pack` prints the command that erases the region first: a shorter payload leaves the end of an older, longer one
  in flash. `me seal` says the same with its `wipe:` line. `me sysw show` says how many bytes follow the container in a file.
- A card in capitals (`md1`, `mk1`, `ms1`, `mt1`, `mr1`) is read by `me sysw pack`, `me seal` and `me hash`, as it is by the
  other verbs: the payload and its number are those of the card in lowercase.
- `me sysw pack` says when a record is given twice, and for a payload that is too long whether splitting can help. It uses the
  clock for a `now:` record up to 2038-01-19, the last time that such a record takes. `--passphrase-ask` without a terminal says so.
- `me bundle` says which strings of a set are missing, that the strings of an md1 card were given more than once, on which line
  a bad string stands, and that others can read the file the manifest went to. A preview that fails takes away the plates it
  drew, so the same command works again.
- A testnet key with its origin and no script is told that the script is missing. `me sysw show` calls a set of mt1 strings
  INCOMPLETE only when a string is missing, else NOT FULLY SIGNED or FAULTY. `me seal` says "encrypted section" where it said
  "secret section".
- A crash of `me` writes no core file, and no other process of the same user can read its memory (Linux, FreeBSD; on macOS the
  core limit alone).
- A shown passphrase is called void wherever no payload came of it: a payload that is too long, an `--out` that is a folder or a
  terminal. `me sysw pack` and `me sysw wipe` into a pipe whose reader has gone exit 32 and say that no payload arrived.
- `me sysw pack --allow-argv-secret` says, as `me seal` does, that the secret is in the shell's history. A
  passphrase typed after a flag that does not exist (`--passphrase`, `--password`, `--pasphrase` ...) or that takes no value
  (`--passphrase-ask=...`) is refused with the way to take it out of the history, and `--no-passphrase` is never offered, as a
  tip or in the usage line.
- `me sysw pack` and `me sysw show` warn of an input signed with a hash type other than SIGHASH_ALL, name the input, and say
  what others can still change. The exit status stays the same. A taproot signature of 64 bytes counts as SIGHASH_ALL.
- `me seal`: the load line says `-t uf2` when the name of the file does not end in `.uf2`. picotool goes by the name: it wrote a
  file named `.bin` as it stands to the start of the flash, over the firmware.
- A signature is read as a script only when it is one that a wallet writes. That took a signed input for one without a signature
  in 1 of 15 million cases of a 64-byte taproot signature, now in 1 of 380,000 million.
- The text about a secret in the shell history no longer prints a script that rewrites the history, and no longer promises
  that the secret is gone. It says that the shell may have kept the command and the secret; that for a secret that guards real
  money the safe way is a new one, since copies can stay behind that nobody finds; one line for bash and zsh and two for fish,
  to take the command out (in fish the answer is the number of every line that shows the command, each typed twice with two
  dots, as in `1..1` or `1..1 2..2`); on macOS, to do the
  same in the main history file by its name, and to delete the copies that Terminal keeps for each window; and that your
  editor, your shell or a backup can hold a copy. Every other terminal is closed first, and the one in hand last.
- The release archives hold `LICENSE`, `UNLICENSE` and the licence texts of the Rust crates, of the Rust and Go standard
  libraries and of musl; `VERIFY.txt` says in which folder its commands are run. The programs are built with `--locked`.
- An unsealed payload with a byte set in a header field that only a sealed one uses (kdf, aead, iterations, salt, iv) is
  refused by `me sysw show` (exit 2), and by the device. `me` always wrote zeros there.
- A `now:` record with a zero in front of its seconds or its height is refused, so that one time has one record. `me` never
  wrote one.
- An extended key at depth 0 that names a parent key or a child number is refused, as BIP-32 and Bitcoin Core do.
- `me sysw pack`: a `text:` record that is empty or holds only spaces and line breaks is refused (exit 2): its plate would
  stay blank.
- Every text about such an input says it "is not fully signed (no signature, or fewer than its script asks for)".
- `me sysw pack` and `me seal`: a passphrase that `me` made and cannot show (standard error closed or read-only; for
  `seal` also a failed write) is exit 32 and writes no payload; before, a payload was written that nobody could open.

### Changed

- `me sysw pack --as descriptor` warns, once per key, when the input gives a key an origin path with fingerprint
  `00000000`, which the record does not carry, and then no longer says "Nothing else is lost.".
- `me bundle` of an mk1 card whose strings are given more than once says so, in place of "incomplete/inconsistent". A
  card that is also short or mixed keeps that message.
- `me sysw pack` with a `text:` record says that free text is never encrypted, also beside a secret record. When the
  text holds what reads as a seed phrase, an ms1 string or a private key, it warns, and names the record and the kind, never
  the text. The payload is the same as before.
- The texts that send you to the device to type an `ms1` card name the menu that the device has now: Backup Wallet > Input
  Seed > M*1 STRING.
- The note about the added `<0;1>/*` asks you to compare the addresses, in place of saying that they do not change.
- `me seal` shows the passphrase it made before it writes the payload, so the notice comes above `me: wrote …`.
- `me sysw pack` and `me seal`: when the `--out` file cannot be written after the passphrase was shown, the last line says
  that the passphrase opens nothing. So does `me sysw pack` when the payload goes to standard output and that write fails.
- The command-line refusal of an ms1-shaped argument says how to give a file with such a name: by its full path.
- The command-line refusal of words that are not a phrase now says that one "has an extra word beside it" may be the cause.
- The refusal of a readable file on standard output says that `umask 077` needs a new file name: `>` keeps the permissions of
  a file that is there, so the same command was refused again.
- `me bundle --preview` of a folder that does not exist says so and says to make it first. The README example makes it.
- The `cp` line for an old `me-preview` gives the full path as one shell word, so it works in a folder with a space.
- A multisig that names one key twice: the refusal no longer offers to take one out, which is another wallet.

## [0.18.0] - 2026-12-26

### Refused now that passed before

- `me sysw pack`: an mk1 card whose path does not fit its key is refused (exit 8) also when one of its lines is given
  twice; it was packed.
- `me sysw pack --out` and `me sysw wipe --out`: a terminal (`/dev/tty`) is refused (exit 8), as a terminal on stdout was.

### Changed

- On the command line `--allow-argv-secret` no longer lifts two quoted 12-word halves that also read as one 24-word
  phrase (exit 8), and an ms1 string typed in groups gets the secret refusal (exit 8), not the usage or placing error.
- The refusal of a secret on the command line prints a command that takes that record: `me seal` for a seed given to
  `me seal`, else `me sysw pack`, with `--pack-preimage` for a hashlock preimage.
- An address or a record with a prefix (`key:`, `text:`, `tx:` ...) where a card is expected is named by its prefix only.
- The sealing line of `me sysw pack` says that the device may classify an unconfirmed md1 or mk1 record as secret.
- `me gui-schema` offers `random`, `zeros` and `ones` for `sysw wipe --fill`.
- **`me sysw pack` of a descriptor shows the first two receive addresses** (`address 0:` and `address 1:`) and asks for
  both to be compared; before, it showed address 0 alone, and `wsh(multi(…))` and `wsh(sortedmulti(…))` of the same keys
  can share that one. A wallet with no wildcard has one address and is shown as before. The line `wallet-id: none` says
  "by addresses 0 and 1".
- **Key cards are read as mk1 version 1.** A card of version 0 (mk-cli 0.23.0 and earlier) is refused by every verb (exit 2):
  `mk1 version 0 is not one this release reads (it reads 1)`. A card with a wallet tie and one without are packed, shown,
  converted and planned alike. A card that says it names a wallet and names none, or names its wallets out of order, is refused (exit 2).
- **`me bundle` and `me sysw pack --expect descriptor,cosigner` compare the wallet that the keys make with the wallets that the
  key cards name**, as md 0.28.0 does, in place of the ids of the wallet and its shape:
  - At least one card names the wallet: a note says how many do. A card that names none gets a note, and one that names other
    wallets only gets a warning. For an md1 with all its keys only these last two lines are printed, for cards that hold its keys.
    With such a warning, addresses 0 and 1 are shown (not for an md1 with all its keys, which shows none). Every line that asks
    for a comparison asks for the first two addresses: `multi` in place of `sortedmulti` can share the first.
  - **Cards name a wallet, and none names the one that the keys make: refused** (exit 8, nothing written, no flag). Before,
    a warning was printed and the set was called a backup. Plain `me sysw pack` warns once and packs.
  - No card names a wallet: a warning, with addresses 0 and 1 to compare.
  - Keys that the cards fit in more than one way: the wallet that a card names is taken. Before, such a set was refused. One that
    lacks a card is planned if a card at hand names a wallet.
  - Keys are missing, and two of the cards name different wallets: a note says so.
- More mk1 cards than the md1 has keys, where another card could as well be the one too many: the refusal lists the cards by the wallet
  they name and picks none. One key on two cards of different wallets is listed there too.
- An md1 card with a `multi` or `sortedmulti` of more keys than its script can hold is no longer read (md-codec 0.55.0): `me bundle`
  gives that reason (exit 2, before 8), and `me sysw pack` packs its strings as ones that it cannot decode. Both still
  say that the card is no backup and to send no money to the wallet, now with md-codec's reason; with
  `--expect descriptor` that is a refusal (exit 1).
- `sh2-flash` runs the release image check on images that are already signed.
- Signing needs complete image metadata before and after, and gives the signed file its name only after the last check.
- Pins: md-codec 0.55.0 and mk-codec 0.9.0.

## [0.17.0] - 2026-12-24

### Refused now that passed before

Each is described below. Exit 8 unless another code is given.

- `me bundle`: md1 and mk1 cards that conflict; mk1 cards of both networks; two or more different md1 cards; an md1 card that md restores no wallet from.
- `me sysw pack --expect descriptor,cosigner`: conflicting cards, cards that lack a key, two or more different md1 cards, or an
  md1 card that md restores no wallet from.
- `me bundle` and `me sysw pack`: a path whose coin type does not fit its key (`--accept-coin-type-mismatch` writes it anyway).
- `me sysw pack`: a `pass:` record that is not 1 to 100 printable ASCII characters; one with a space at an end
  (`--passphrase-exact` packs it as given); a `text:` record with a character the plate fonts cannot draw (exit 2).
- `me sysw pack --as md1`: a test-network key that would be given a mainnet path (exit 2).
- `me sysw pack --passphrase-ask`: two different answers, or more than 24 words (exit 2).
- `me seal`: an md1 or mk1 card that lacks a string (exit 2).
- `me seal` and `me sysw pack`: a passphrase `me` made that cannot be shown (exit 32).
- `me-preview render --out FILE`: a file or link already at `FILE` (exit 1).

### Changed

- **`me bundle` refuses md1 and mk1 cards that conflict** (exit 8, nothing written, no flag): a card whose path or fingerprint
  differs from its key in the md1, a card too many, one key on two cards, and keys that the cards fit in more than one way. Before,
  such a set was called a backup. The coin-type lines for an md1 slot against its mk1 card are gone with it, so
  `--accept-coin-type-mismatch` no longer writes such a set.
- **`me bundle` and `me sysw pack --expect descriptor,cosigner` refuse an md1 card that is no backup** (exit 8, nothing
  written, no flag; the line begins `this md1 card is no backup`): the policy fails a miniscript type, timelock or size rule
  or has a taproot leaf that can never be satisfied, or the card has all its keys and no address can be derived from them.
  md restores no wallet from such a card, whatever mk1 cards are given with it. Send no money to that wallet; if it holds
  some, keep the card and every seed.
- **`me bundle` no longer calls a set that lacks keys a backup.** An md1 with no or some of its keys, and not an mk1 card for each
  key, is still planned (exit 0), but the first line names each key without a card, in place of `backup needs`.
  An md1 whose keys' order no card can tell is refused (exit 8) also when no mk1 card is given.
- **`me bundle` and `me sysw pack --expect descriptor,cosigner` take one md1 card at a time.** Two or more different md1 cards are
  refused (exit 8, nothing written, no flag): the cards often cannot show which wallet a key card is of, so nobody can tell whether
  each backup is whole. Run `me bundle` once for each md1 card, with that wallet's own mk1 cards. The same md1 card given twice
  is not two cards (a second copy of a card of several strings is still refused by `me bundle`, exit 2). Plain `me sysw pack` still packs several wallets; it says once on stderr that their key cards were not compared.
- **`me bundle` and `me sysw pack --expect descriptor,cosigner` print what md says about the cards of a backup**, on stderr, each
  line once: the ids of the wallet and of its shape; the cards whose stub matches the wallet, and those whose stub matches only the
  shape (a card of another wallet of that shape looks the same); a warning for each card whose stub matches neither, which can be a
  card of another wallet; address 0, to compare with the wallet software; a path that the md1 card leaves out; and a spend path that needs no key. Where md is silent or names a
  wrong wait, `me` says that it could not check a path, and gives the wait that the chain enforces for `older()`. The verdict and
  the exit code are unchanged. They come before `backup needs`, which is no longer the first line.
- **`me sysw pack --expect descriptor,cosigner` refuses both kinds of set** (exit 8). Without that claim `me sysw pack` prints one
  warning for cards that conflict; its exit code is unchanged. With `--expect`, and for a card given twice, the chunk-set-id
  warning of an mk1 card comes once, no longer twice.
- **A `pass:` record of `me sysw pack` holds 1 to 100 printable ASCII characters** (0x20 to 0x7e), as the SeedHammer's passphrase
  screen and the toolkit do. Any other (a line break at the end, a tab, an accented letter, an empty one) is refused with exit 8,
  before a passphrase is made; no flag lifts it. The line names an unseen character and its place and does not show the passphrase.
- **`me sysw pack` refuses a `pass:` record with a space at an end** (exit 8, nothing written): a passphrase that begins or ends with a
  space, or holds nothing else. The space does not show on paper or on a screen, and the passphrase
  without it opens another wallet. New flag `--passphrase-exact` packs the record exactly as given, as before.
- **A path's coin type is checked against its key.** `me sysw pack` (descriptor keys, `key:` records, mk1 cards) and `me bundle`
  (each mk1 card's own path) refuse a coin type `0h` path with a test
  key, or a `1h` path with a mainnet key: exit 8, nothing written. `--accept-coin-type-mismatch` keeps the key and path as written
  and prints a warning for each.
- **`me bundle` refuses mk1 cards of both networks** (exit 8, no flag).
- **`me bundle --manifest -` writes the JSON to stdout**, as without the flag; before, it made a file named `-`. Use `./-` for that name.
- **`--out -` before a verb counts as no `--out`** for every verb; before, a verb that takes no `--out` refused it (exit 64), and a
  real `--out` after the verb clashed with it.
- `me sysw show` says only `confirmed` or `unconfirmed` of an md1 or mk1 record; the words about the legend stay for mt1.
- `me --out` and `me bundle --manifest` no longer say "wrote ... to" for a stream such as `/dev/stdout`.
- **`me-preview render --out FILE` never replaces.** A file or a link at `FILE` is refused with exit 1, before the input is read.
- **`me seal` refuses an md1 or mk1 card that lacks a string** (exit 2) and names the missing strings, before a passphrase is made; the
  library's `seal_v2` refuses it too. The machine labels the strings it gets as the whole card.
- **`--as descriptor` writes the path of a bare key.** A key that names no path gets `/<0;1>/*` (receive and change), the path the
  shown address 0 is derived with; before, the record left it out and Bitcoin Core read another wallet from the plate. A line on
  stderr names each such key, with `--as md1` too. The record grows by 8 characters per key.
- **`--as descriptor` warns when a record fits no plate**, or may not fit one (over 653 characters), and names `--as md1` where that
  packs the wallet. The exit code is unchanged.
- **`me sysw pack --passphrase-ask` asks twice** and refuses two different answers (exit 2). More than 24 words are refused (exit 2):
  the machine takes 24.
- **`me bundle` warns when the policy card is missing.** With mk1 cards and no md1, the count is given as the count of these key cards,
  no longer as what the backup needs. Exit 0 and the JSON are as before.
- `me hash` says on stderr and in its help that its number is for a `me seal` payload; for a `me sysw pack` payload see `me sysw show`.

### Fixed

- **A passphrase `me` made that cannot be shown is a failure** (`me seal`, `me sysw pack`): exit 32, and `sysw pack` writes no file.
- **`me sysw pack --as md1` no longer writes a derivation path nobody gave without a word.** A key with no `[…]` origin gets a path
  from its script (or, for a single key, its version), and the md1 card states it: each such path is now named on stderr, with what to
  do if it is wrong. A test-network key given a mainnet path this way is refused (exit 2); write the path before the key as
  `[00000000/<path>]`, without a leading `m/`, and delete the old `#…` checksum.
- A seed phrase in another BIP-39 language is refused by `me sysw pack` and `me seal` for that reason, with the `ms encode --language`
  command that keeps the wallet. The old texts called it no BIP-39 mnemonic, or a string to regroup.
- The printed command that encodes a `text:` body now gives one line for any length (`xxd -p | tr -d '\n'`). The old `xxd -p -c 256`
  broke a text over 256 bytes into two lines, which `me sysw pack` refused.
- On macOS, `--out /dev/stdout` or `--out /dev/fd/N` redirected onto the `--in` file is refused like any other output that is the
  input. Tested on Linux with the macOS answer simulated; not yet run on a Mac.
- **`me sysw pack` refuses a `text:` record that the device cannot engrave** (F-706). The SeedHammer II plate fonts draw
  printable ASCII only. A record with any other character (an accented letter, a no-break space, a tab, a carriage return)
  was packed, and the device then crashed at the engrave step. It is now refused, with the record's number and the
  character's place in the text: exit 2, nothing written. A line feed still breaks the line.
- **`me sysw show` says when a descriptor record names no path** after a bare key: the text it shows has `/<0;1>/*`, the record
  does not. The warning names the keys and the `me sysw pack --as descriptor` command that writes the path.
- Where no plate fits a record and md1 cannot carry the wallet, the line now says to run `--as md1` to see why.
- A closed or broken stderr no longer changes a command's exit status. The one exception is a passphrase `me` made (above).
- Diagnostics: a `zpub` or other key spelling is named as it was given, not as `xpub`; one origin fault shared by several keys is
  one line that names each key; the advice for cards that do not match depends on which cards are present; `me bundle` reads a
  `00000000` fingerprint as unknown; a fault in card strings that names no record says to give one card at a time.

## [0.16.0] - 2026-12-23

### Changed

- **One version rule for md1, mk1, ms1, mt1 and mr1** (SPEC_versioning v0.1). `me` reads md1 and mr1 at version 1 (they begin `md1p`,
  `mr1p`), mk1 and ms1 at version 0, and mt1 at version 1. Strings of the earlier md1 and mr1 layouts are not read. md-codec, mk-codec,
  ms-codec and mt-codec move to the merge commits that carry the rule. A string, a kit card, a stored payload or an ms1 kind of a
  version this release does not read is refused by name; a container's reserved byte 11 must be 0.
  `mk1`, `ms1` and `mt1` strings made by earlier releases are still read. A word card made from an `mk1` card is still read too; a
  word card made from an `md1` card holds the old card's bytes and is not: make it again from the new card, and keep the old one
  until you have.

- **The firmware must carry the same rule.** No released SeedHammer II firmware does: `fork-v0.0.0-bgcfe57cd` reads md1 versions
  4 and 8 only, so it cannot read an md1 card from this `me`, and it holds at most 24 sealed records. Use firmware built from
  bg002h/seedhammer at `2e6a1a8e` or later, and do not load `mr1` cards from this release on older firmware.

- **`me` refuses to write a card it cannot read.** `bundle`, `sysw pack`, `ndef`, `seal` and `hash` refuse an md1, mk1, mt1 or mr1
  with a version, field, type or reserved bit this release does not read: exit 2, nothing written. `sysw show` still shows a stored
  payload and prints the same sentence beside the record, and still exits 0.

- **`--as md1` mints through md-codec's checked writer** (`md_codec::authoring::split`; Daybreak me-A). The writer refuses a policy
  that fails the miniscript type check, a key with no origin, a zero-delay relative lock, or an `older()` value
  containing bits BIP 68 discards. No wallet `me` admits reaches those
  refusals: it caps keys at 20 (15 under a bare `sh`), needs every key's origin to match its depth, and reads no time locks. So the
  same wallets are accepted as before, but the cards are new: they begin `md1p`, and an md1 card made by an earlier `me` is not read.
  Make it again from the full wallet descriptor, with its keys and origins (`me sysw pack --as md1`), and do not throw the old card
  away until the new one is made and checked. If the old card is your only copy of the descriptor, md-cli 0.24.0 (tag
  `descriptor-mnemonic-md-cli-v0.24.0`) still reads it: `md descriptor <all the card's md1 strings>` prints the descriptor with its
  keys and origins (add `--network testnet`, `signet` or `regtest` for a test wallet), and `me` takes that line with `--as md1`.
  Exit codes are unchanged.
- **More secrets on the command line are refused** (exit 8, before anything is parsed or read): a BIP-39 phrase from a word list
  other than English, a codex32 string or `ms1` that `me` cannot place as written, twelve or more BIP-39 words whose checksum does
  not verify, and a record written with a label, capitals or extra spaces. `--allow-argv-secret` does not lift these. Where
  `me` 0.15.0 failed on such a line with exit 2 or 64, this release exits 8.
- **`me sysw pack` lists what it packed** (`packed:` and one line per record, on stderr), and `me sysw show` prints a `records:`
  line with the count.
- **The plate-titles block of `me seal` takes 59 titles** (it took 33): `SEED <A-P>: DEVICE`, `ROOT <1-9>: OFFLINE PC` and
  `ROOT: OFFLINE PC` are new, and the refusal reads `titles block line <n> is not one of the 59 plate titles`.
- **Usage and file errors no longer print argument text** (MBG-W7..W9). A usage error names the position
  of the argument, not its text (`error: unrecognized subcommand at position 1 (not echoed)`); a file error
  names the file by its flag (`me: cannot read the --in file: <error>`). A failing `me-preview` render is
  reported by plate file name and exit code; the sidecar's own message is no longer shown, because it can
  name the `--preview` directory. Exit codes are unchanged.
- **`me seal` accepts up to 1024 records** (it accepted 24). A 7-key wallet backup (26 records)
  was refused although its section was a quarter of the 8191-byte cap; the byte caps (8191 per section, 512 per
  record) are unchanged and are now the limit a wallet can reach. Both refusals name the remedy: seal the records as
  two or more payloads. Firmware from bg002h/seedhammer `8b0b772` on accepts the same count; no released firmware does yet.
  Exit codes are unchanged.
- **`me bundle`'s partial-keys note names another md1 card as a source** (Daybreak ME-10). For each key slot the
  policy lacks, keep an mk1 card or another md1 card that carries it (or the seed); `me bundle` does not check whether
  other cards supply those keys. Exit codes are unchanged.
- **An origin mismatch (E3) prints `wallet-id: none`** (ME-15), and `--as md1` prints no `template:` line for it.
  Exit codes are unchanged.

### Fixed

- **The script contract (§6j J3, J4, J6, J8).** `--out -` is stdout, as if `--out` were not given, on the converter,
  `sysw pack` and `sysw wipe` (it used to create a file named `-`); `seal` refuses it (exit 64). An `--out` or
  `--manifest` that is the `--in` file is refused (exit 8). Replacing an existing file prints `me: replaced <path>`.
  One leading UTF-8 BOM is ignored by the converter, `bundle` and `seal`. `--out -` beside `--stdout`, `--hex` or
  `--base64` on the converter is that encoding to stdout. `seal` accepts CRLF line endings. A stdin read at a terminal
  prints one line saying what it reads and how to end it; what is typed is shown (no stdin read turns echo off; a holder must see the seed they type). The `--passphrase-ask` prompt still hides the passphrase.
- **`--in -` reads stdin** (§6j J1) on `me`, `ndef`, `bundle`, `seal` and `sysw pack`, as no `--in` does;
  it used to open a file named `-` (exit 32). `me sysw show -` reads the container from stdin. A file named `-` is
  `./-`.
- **`--out /dev/null` is written** (mnemonic-io-lib 0.1.6). `me sysw pack --out /dev/null` and the converter's `--out /dev/null` exited 32 with "Operation not permitted"; they now write into the device and exit 0. A FIFO or terminal named by `--out` keeps its own mode.
- **A stream `--out` is no longer named as a file to read back.** After a write to `/dev/null`, a FIFO, a terminal or `/dev/stdout`, `me sysw pack`'s `re-print it with:` line and `me seal`'s `load:` line named that path, which holds no container (`me sysw show /dev/null` exits 2); they now print `<the file you just wrote>` there, as `me sysw pack` without `--out` does.
- **A FIFO or terminal another user could read is not written** (mnemonic-io-lib 0.1.7). An `--out` that names this user's FIFO whose mode gives group or other any bit exits 32 with `me: cannot write the output: the --out file: a FIFO other users could have opened (mode NNN): use a new FIFO made with mkfifo -m 600`; a terminal another user owns, named directly or through a symlink, exits 32 with `Permission denied (os error 13)`. Nothing is written. A FIFO made with `mkfifo -m 600` is written as before.
- **`me seal` refuses a BIP-39 phrase written with lookalike letters** (ME-SH03). A fullwidth or U+017F letter
  parsed as an English word on the host, and the machine refused the payload after the key derivation; `me seal` now
  refuses it (exit 2) and names the byte.

### Added

- **`me sysw show --path-stdin`** reads the container's file name from stdin, one line, byte for byte.

## [0.15.0] - 2026-12-02

### Added

- **`me ndef`**: the NFC converter has a verb of its own (GUI tabs spec §3.2, Brian 2026-12-02).
  Bare `me` stays its alias: `me ndef <flags>` and `me <flags>` take the same options and give the
  same output, exit codes and errors. `me ndef --help` prints the verb's page.
- **`me gui-schema`** (hidden; not listed in `--help`): one line of JSON describing the flag surface
  for mnemonic-gui, schema version 5. See `design/DESIGN_me_gui_schema_ndef.md`.

## [0.14.0] - 2026-11-30

### Changed

- **Exit codes follow the constellation exit-code spec** (`SPEC_constellation_exit_codes.md`, rev 5).
  The numbers come from `mnemonic_io_lib::exit` (0.1.4), and the root `--help` ends with the spec's
  legend. **Breaking for scripts that test `me`'s exit status:**

  "Was" is the code just before this change. Three rows were also changed by the unreleased fixes
  below, so v0.13.0 differs there: a non-UTF-8 argument panicked (101); a failed write exited 0,
  101 or 2 (bh-me-I4); a `--manifest` over a plate preview overwrote it at 0 (bh-me-I10).

  | was | now | what |
  | --- | --- | --- |
  | 2 | 64 | a bad command line (clap), no output mode, `--iterations`, a bad `--expect` value, `--fill`, records both on argv and via `--in`, `me hash` with no records |
  | 2 after reading (sealed) / 0, ignored (public) | 64 | `sysw pack --passphrase-words` outside 2..=24: now judged before any input is read |
  | 2 (a 101 panic in v0.13.0) | 64 | an argument that is not UTF-8 |
  | 3 | 8 | a secret or bearer record on argv; `me seal` given seed material without `--seal-secret`; the descriptor row "mixed network" |
  | 2 | 8 | `--as` omitted for a descriptor (the choice block); a terminal or world-readable stdout; `--manifest` naming a plate preview; a preview directory that already holds plate artifacts |
  | 3 | 2 | an `ms1` given to the converter or `bundle`; every other descriptor refusal row (from the gate or `--as`) |
  | 4 | 2 | an invalid md1/mk1/mt1 string to the converter; `bundle`'s invalid, incomplete or transaction input; `sysw pack` record and container refusals, several records under `--as`; `sysw show` on a damaged container |
  | 4 | 8 | `sysw pack` given an unsigned transaction, a preimage carrier without `--pack-preimage`, or a digest-shaped phrase |
  | 4 | 1 | `--expect` not met (a check said no) |
  | 1 | 32 | a failed write: stdout, `--out`, `--manifest` |
  | 2 | 32 | a failed read (`--in`, `sysw show <file>`), `ME_PREVIEW_BIN` set but missing, a sidecar version mismatch, a preview path that is not a directory, the passphrase prompt failing |
  | 4 | 32 | the preview sidecar failing to render, or writing no usable file |
  | 2 | 101 | the manifest cannot be serialised (a bug) |
  | 2 | 2 | empty input (unchanged) |

  A `--expect` failure and an invalid card in the same run sum (3). The table is pinned by
  per-type tests (R13) and `tests/exit_digits.rs`.

### Fixed

- An unrecognized card prefix no longer echoes the input. The sealing summary
  marks unconfirmed md1 and mk1 records as unsealed.
- `--as md1` refuses an extended key whose origin contradicts its depth or
  child number (previously accepted, now exit 2 under the table above).
  The md-codec update also checks that its own output decodes before
  returning a card. The mt-codec update stops confirming mt1 sets whose
  chunk sizes do not follow the balanced split rule.

- **A write the destination refused is no longer reported as success** (bughunt-1119 bh-me-I4, Important;
  ruling T6). `me sysw pack` and the converter's `--stdout` exited 0, with the pack card and its digest, when
  stdout was a full disk or a read-only descriptor and nothing reached it; `--hex`, `--base64`, `me bundle`,
  `me hash` and `me sysw show` panicked (exit 101), also on a closed pipe. Every stdout write is now flushed
  and checked: a closed pipe only stops the output, any other error prints `me: cannot write the output:
  <error>` and exits 1, and no card follows. A failed `--out`/`--manifest` write now prints `me: cannot write
  the output: <path>: <error>` and says whether the file is unchanged, and exits 1 (was exit 2). Through
  mnemonic-io-lib 0.1.3, `--out /dev/stdout` writes into the open stream and never empties the file behind it.
- **`me bundle --manifest` can no longer overwrite a plate preview** (bughunt-1119 bh-me-I10, Important).
  A manifest path that is one of the `--preview` plates (also through a symlink or a hard link) is refused
  with exit 2 before anything is rendered or written; it used to replace the rendered plate at exit 0.
- **The packed descriptor keeps an extended key's own depth and child number** (security sweep
  canonical-keeps-xpub-depth, Important; FOLLOWUPS sh2-me-canonical-depth). `me` rebuilt them from
  the origin path, so a key whose depth or child number differed from its path (a depth-4 key
  promoted to `pkh(…)`, or `pkh(<depth-4 xpub>)` with no origin) was packed as an xpub string the
  holder had never seen, and the device encoded the same input differently. The key material and
  addresses were never affected. The promotion announcement's last line now reads "The key's version
  bytes may be normalised (`zpub` becomes `xpub`); its depth, child number and key material are
  unchanged." Exit codes are unchanged.
- **`me bundle --preview` trusts the sidecar's version probe only when it exits 0 and prints exactly `me-preview <version>`** (bughunt-1119 bh-me-I19, Important). A probe that exits non-zero is refused with exit 2 and the sidecar's stderr; any other output shape is refused as before for an unreadable version; no plate is rendered. `scripts/build-preview.sh --check` no longer approves a sidecar whose probe exits non-zero, and compares the probe's stdout only. The developer gates bh-me-I12, I13 and I14 (mt1 vector generator, SH2 demo build) are fixed alongside.
- **A converter option typed before a subcommand is honoured or refused, printed
  commands quote their path, and `me-preview` refuses a stray operand**
  (bughunt-1119 bh-me-I3, bh-me-I11 and bh-me-I18, all Important; ruling T32).
  `me --in f sysw pack ...` read stdin and dropped `--in`; `me --out f seal ...`
  failed on a missing `--out`. Each of `--in`, `--out` and
  `--allow-world-readable` before `bundle`, `seal`, `sysw pack` or `sysw wipe`
  now behaves as if given after it when that subcommand has an option of the
  same name; a different value given in both places, or an option the
  subcommand does not have, exits 2 and names the option, before anything is
  read or written. The pack card's `re-print it with: me sysw show ...` line and
  `seal`'s `picotool load --verify ...` line print the path as one shell word
  (quoted when it needs it; a path that is not UTF-8 or carries a control
  character or a backslash prints `<the file you just wrote>`). `me-preview
  render` refuses an operand after its flags (exit 1) instead of ignoring
  everything from it on. Exit codes elsewhere are unchanged.
- **Descriptor intake refuses a `{label, descriptor}` JSON that names a field
  twice, and an unhardened path index of 2^31 or more** (bughunt-1119 bh-me-I2
  and bh-me-I15, both Important; ruling T31). A top-level member named twice,
  exact or under Go `encoding/json`'s case fold (ASCII case, U+017F, U+212A),
  made `me` read one wallet and the device another (measured: 2-of-3 against
  1-of-3); it now exits 3 with its own sentence naming the colliding members.
  A path index such as `2147483696` was silently rewritten as the hardened
  `48h` in the backup's recorded origin; it is now refused with the existing
  "is not a path" texts. Exit codes elsewhere are unchanged.
- **`me bundle` names the cosigner keys a partly keyed md1 does not carry**
  (bughunt-1119 bh-me-C1, Critical). A 2-of-3 md1 carrying one xpub got a
  checklist that said nothing about the other two, at exit 0; F-602 had
  covered only the key-less template. Each such policy now gets a NOTE naming
  its missing key slots (with each slot's fingerprint when the card carries
  it), and the manifest gains `missing_keys`: one entry per md1 policy that
  lacks any xpub, key-less templates included. Exit codes and all other fields
  are unchanged.
- **`me sysw show` refuses a public section that is not UTF-8, and `sysw::region_image` refuses a short
  container** (bughunt-1119 bh-me-I8 and bh-me-I7, both Important). `show` printed an identity, skipped the digest
  and the records in silence, and exited 0; it now exits 4 and names the file offset where UTF-8 decoding first
  fails, and prints no identity or digest. `region_image` padded a container shorter than its header declares into
  a full region image the reader then refused; it now returns the `TooShort` error `open` returns. Exit codes
  elsewhere are unchanged.
- **`me sysw pack` refuses a record whose spelling differs from the one it would write**
  (bughunt-1119 bh-me-I1, I6, I9 and I17, all Important; closes F-245). A record with a line break, leading or
  trailing whitespace, a BIP-39 mnemonic whose words are not separated by single spaces, or a `text:`/`pass:` body
  that is not UTF-8 used to pack at exit 0 and was written as given: padding was engraved, a wrapped record came back
  as several, and the device did not recognise the seed. Each now exits 4 with a sentence naming the rule, before any
  passphrase is generated. One byte-order mark at the start of `--in` or stdin is now removed (it used to be refused).
  Classification and readers are unchanged.

## [0.13.0] - 2026-11-04

### Added

- **`sysw::region_image`**, the library form of `me sysw pack --region`
  (F-700). It pads a packed container with `0xFF` to the full 64 KiB region
  and refuses a blob larger than the region or one the reader would not
  parse. The CLI now pads through it; its output and messages are unchanged.
- **A `cli` feature, on by default** (F-700). clap and rpassword, used only by
  the `me` binary, sit behind it. A library user depends with
  `default-features = false` and links no CLI crate; CI builds that form.

### Changed

- **Test `bughunt_me_01` skips where `unshare --map-auto` has no subuid range**
  (the GitHub runner), and fails there under `ME_REQUIRE_USERNS=1`, as
  `ME_REQUIRE_GO=1` does for the Go oracle.
- **md-codec moves from 0.47.0 to 0.48.4** (F-700), the same rev
  mnemonic-refugium pins, so a program linking both holds one md-codec. 0.48.x
  adds API and changes no wire format.

## [0.12.0] - 2026-09-24

`me sysw pack` stops on a hashlock phrase that looks like a digest, as
`ms hashlock` does.

### Changed

- **Newly stopped: a `phrase:` record whose phrase is exactly 40 or 64 hex
  characters** (F-677). `ms hashlock` warns and stops on such a phrase (F-539),
  and `me sysw pack --pack-preimage` packed it at exit 0. Hashing it commits the
  wallet to the ASCII of those characters, NOT to the digest they spell. It now
  exits 4 before the passphrase ceremony, in `ms hashlock`'s own words, naming
  the record by index and the width, never the phrase. **Remedy:** a digest
  you already hold goes in a `hash:` record (`me sysw pack
  'hash:[<kind>:]<digest>'`) or `md compose --path '...,<kind>=<digest>'`. If
  the phrase really is yours, re-run with `--phrase-looks-like-digest-ok`, the
  same flag `ms hashlock` takes. The rule is ms-codec's
  `hashlock::looks_like_digest`, so the two tools stop on the same phrases. A
  record `ms hashlock --emit-record --phrase-looks-like-digest-ok` produced
  needs the flag again here.

### Breaking (library)

- `sysw::SyswError` gains `PhraseLooksLikeDigest(usize, usize)` (record index,
  width).
- `sysw::Admission` gains `phrase_looks_like_digest_ok: bool`. A struct
  literal without `..Default::default()` no longer compiles.

## [0.11.0] - 2026-09-23

`me` reads md1 wire version 8 (F-449 kind 1, the Liana unspendable internal
key), and it never states a plate count, or a card confirmation, that it did
not compute.

### Changed

- **md-codec 0.47.0 by git rev** (descriptor-mnemonic `cf35d61a`,
  `descriptor-mnemonic-md-cli-v0.19.0`), in place of crates.io 0.42, with the
  root `[patch.crates-io]` pinning rust-miniscript at `ff4732e5`, which
  md-codec 0.47 requires. `me` now decodes version-8 md1 plates, which it did
  not before: `me bundle` counts a version-8 template's key slots and prints
  its TEMPLATE note, and `me sysw` confirms a version-8 card.
- A testnet key (`tpub`) in a `key:` record is refused as unsupported
  ("complex-policy derivation is mainnet-only (SPEC §4f)"), with its own error
  variant, where it was admitted and seated before (`1cbecbfd`).

### Fixed

- **`me bundle` never counts a plate it cannot decode (F-635).** An unchunked
  md1 plate that passed its checksum but did not decode was skipped for the
  completeness claim while still being counted as a plate, so the checklist
  could say "backup needs 1 public plate" for a template with no TEMPLATE
  note. It is now refused (exit 4), as the chunked shape already was: an
  unsupported wire version is named ("got 12; accepted versions: 4, 8"), and
  any other failure names the codec error. It was affected at wire version 4
  as well as 8.
- **Newly refused: any template whose shape has no canonical derivation path,
  encoded without key origins.** That is wsh miniscript, hashlocks, timelocks
  and tr script trees (for example `md encode` of
  `wsh(or_d(pk(@0/<0;1>/*),and_v(v:pkh(@1/<0;1>/*),older(144))))` with no
  `--path`); a review measured 12 of 20 template shapes in this class. 0.10.0
  counted such a plate as "backup needs 1 public plate" with no TEMPLATE note;
  it now exits 4 saying the plate carries no key origin, so `me` cannot count
  what a restore needs. The plate is not broken, and `md decode` still reads it
  as a VERIFY-ME template. The chunked form was already refused, but it was
  called "incomplete/inconsistent"; it now gets the same message. **Remedy:**
  re-encode with origins (`md encode --path <PATH>`, or inline origins such as
  `@0/48'/0'/0'/2'/<0;1>/*`), or engrave the complete set that carries them.
  `md compose` output carries inline origins and is unaffected.
- `me sysw pack`, `me sysw show` and `--expect descriptor|cosigner` name an md1
  at a wire version this build does not read, instead of calling it
  undecodable ("could not decode") or, under `--expect`, a set that "does not
  reassemble". `pack` still warns and proceeds.

### Note

- `me` now confirms version-8 (Liana kind-1) cards. A SeedHammer II board
  flashed BEFORE the F-449 stage 3 firmware cannot read them, and treats such
  a card as a secret. Reflash before engraving a version-8 card.

### Breaking (library)

- `bundle::BundleError::Md1WireVersion(String)` is now `(String, u8)`, which
  carries the version, and `BundleError` gains `Md1Undecodable(String,
  md_codec::Error)` and `Md1MissingOrigin(String, u8)`.
- `sysw::expect::Unmet` gains `UnreadableVersion { kind, index, got }`.
- New: `sysw::record::Unconfirmed` and `sysw::record::mdmk_unconfirmed_why`
  (`mdmk_unconfirmed` keeps its signature).

## [0.10.0] - 2026-09-16

The §6 hash-kind record grammar (SPEC_hashlock_kinds phase 3). ms-codec is
pinned by git rev.

### Changed

- A `hash:` record carries its kind: `ComposerRecord::Hash` carries a
  `HashLock` (which hash, and the digest at that kind's width), not a bare
  `[u8; 32]`, and `hash_record()` takes a `HashLock` and applies §6's producer
  rule: bare for sha256, tagged for the other three. **Breaking (library).**
- `ComposerRecordError::Hash` carries `Option<RecordHashKind>`, so the §8n
  refusal names the kind's OWN width: `hash: <kind> needs exactly <N>
  lowercase hex characters`, plus a distinct line for an unrecognised token,
  where it used to say `hash: must be exactly 64 hex characters` whatever the
  kind.
- `me sysw show` names a hash record's kind instead of calling everything
  sha256.
- ms-codec is a git rev pin (mnemonic-secret), not a crates.io version.
- `sysw::composer_records::phrase_record` returns `Zeroizing<String>`: it is the
  one constructor in that family carrying a secret, and its three siblings build
  public data and keep their plain `String` (F-493). No caller changed — the
  function had none in production when the ruling was made.

- The refusal for a kind-`0x03` record that `--pack-preimage` will not admit is
  composed from the faults actually found: the UPPERCASE spelling is told that
  its id is `hash` in another case and to lowercase it, rather than that its id
  is not `hash` and to re-encode it, and §4.3's "roughly 1 in 256" collision
  sentence now appears only for a well-formed 33-byte payload under a foreign
  id — the one string that can genuinely also be a seed backup (F-504). The
  same records are refused; only the text changed.

### Note

- NOT BREAKING on the wire: a bare `hash:` record packs and decodes exactly as
  before, which is why §6 kept the bare form for sha256 rather than tagging
  all four.

## [0.9.0] - 2026-09-06

Hashlock preimage plates reach the host. A SeedHammer II running the matching
firmware can now cut a HASHLOCK PREIMAGE or HASHLOCK PHRASE plate — a paper-like
steel record of the secret that opens a hashlock spend path — and `me` is what
puts one into a payload.

### Added

- **`me sysw pack --pack-preimage`** admits a hashlock preimage into a payload:
  either an `ms1` kind-`0x03` plate string under the id `hash`, or a new
  `phrase:<hex of "<method>,<phrase>">` record carrying the typed phrase and the
  method that derives its preimage (`hardened` or `sha256`). Without the flag
  both are refused by name, so a preimage can never arrive in a payload by
  accident.
- **Two record classes**, `Preimage` and `Phrase`, so the device can admit them
  at its Wallet Policy program alone and offer them nowhere else.
- **Sealing follows the content**: a payload carrying a preimage or a phrase
  holds SECRET material, so `pack` seals it by default and says so; the
  no-seal path names the record that made it secret.

### Changed

- **`ms-codec` 0.9**, which is where the hashlock phrase rule and the plate's QR
  text now live (they moved out of `ms-cli`, so host and device derive the same
  digest from the same bytes by construction rather than by review).
- `me sysw pack --pack-preimage` names WHICH conjunct of the plate shape a
  kind-0x03 record failed: a record under the id `hash` whose X is not 32 bytes
  is now refused as "under the id `hash` whose X is N bytes, not 32", where it
  used to be told its id was not `hash` and handed the 1-in-256 collision
  sentence that is true only of a 33-byte payload (F-503, the host half). The
  same records are refused; only the text changed. Five seam corpus rows pin
  the F-503 shapes on both sides (`codex32_seam_vectors.json`, re-pinned), the
  fifth being the UPPERCASE spelling the device now also treats as inert
  (F-506).
- `me seal` names the record it refuses by position and section — `record N
  (records count from 0) in the secret section: …` — the way `me sysw pack`
  already does (F-489). Behaviour unchanged: the same records are refused for the
  same reasons; only the sentence gained a locator.

### What didn't change

- No wire format moved. A payload written by 0.8.1 reads the same here, and a
  payload this version writes without `--pack-preimage` is byte-compatible with
  what 0.8.1 wrote.
- A kind-`0x03` string is still refused everywhere `--pack-preimage` is absent,
  and `me` still never places a preimage as a seed.

## [0.8.1] - 2026-09-04

### Added

- **Hashlock H0** (`SPEC_ms_hashlock` §9): a kind-`0x03` hashlock PREIMAGE
  plate is pinned as *never a seed record* on the host. `me sysw pack` now
  NAMES the kind — "is a hashlock PREIMAGE plate (kind 0x03), not a seed
  record" — instead of misdiagnosing it as "outside the profile" and telling
  the operator to re-encode a spend secret as entropy
  (`UnknownReason::PreimagePlate`, `seal::record::preimage_plate`). **`me seal`
  says the same thing**, via a new `RecordError::PreimagePlate` — before, the
  second verb stopped at the raw codec string `reserved-prefix byte was 0x03,
  expected 0x00`, with no kind name and, in a multi-record seal, no way to tell
  which record. H0 shipped
  against ms-codec 0.7, where the codec's prefix gate refused the string; H1b
  moved the refusal onto the codec's success path and the tripwire test
  `tests/preimage_plate_is_not_a_seed.rs` now asserts the named variant.
- Five rows in the shared seam corpus `testdata/codex32_seam_vectors.json`
  (now 13 rows: 2 both / 6 device-only / 5 neither), vendored byte-identical
  into the SeedHammer fork and pinned by sha256 in both suites:
  `preimage-plate-0x03`, `preimage-shape-entr-id` (the shape under the wrong
  id — the kind is the prefix byte, not the id), and two `device_admits: true`
  controls whose payloads begin `0x03`, `bip93-plain-payload-0x03` and
  `bip93-share-payload-0x03`, which the device guard must NOT touch. The fifth,
  `bip93-plain-33-byte-payload-0x03`, pins the deliberate COLLISION: a plain
  BIP-93 secret whose 33-byte seed begins `0x03` is indistinguishable from a
  preimage plate and is refused on both sides (`me` refuses it too, so this is
  convergence). 16-, 20-, 24-, 28- and 32-byte seeds and every share are
  untouched. The S2 pre-capture `testdata/record_corpus_pre_s2.json` grows
  33 → 38 with the same records, all `Unknown`.
- **Hashlock H1b** (`SPEC_ms_hashlock` §9, follow-up F-473): the `ms-codec`
  pin moves `0.7` → `0.8`, so `me` reads the RELEASED hashlock wire. At `0.8`
  the codec DECODES a kind-`0x03` string as `Payload::Preimage`, so the refusal
  H0 shipped is now on the codec's **success** path rather than an accident of
  the old pin: `validate_record` answers `RecordError::PreimagePlate` for a
  decoded preimage and never `RecordKind::Ms`. `Payload` is `#[non_exhaustive]`,
  and the wildcard arm **refuses** — a payload kind a future `ms-codec` minor
  adds cannot be placed as a seed until `me` has decided what it is, and the
  compiler cannot warn about it. `seal::record::preimage_plate` is now
  pin-independent and keyed on the device's own SHAPE (an `ms`-HRP, unshared,
  codex32-valid single with a 33-byte payload whose first byte is `0x03`, the
  same test as the fork's `codex32.IsPreimage`), so a `0x03` single under any
  id — or with a wrong X length the codec can name (`PreimageLengthMismatch`,
  which it reaches only when the string length sits in the profile's length
  sets, i.e. X ∈ {16, 17, 20, 21, 24, 25, 28, 29, 32, 33}) — is named a preimage
  plate on both host verbs rather than falling through to "outside the
  profile". Any other X (18, 19, 22, …) is outside the profile's length sets and
  is refused as exactly that (post-impl M-1).
- An **id/kind mismatch** (`SPEC_ms_hashlock` §1 rule 2, ruling L24) — an `ms1`
  single whose 4-character id and kind byte disagree — is diagnosed as what it
  is on both verbs (`UnknownReason::TagKindMismatch`,
  `RecordError::TagKindMismatch`, `seal::record::id_kind_mismatch`) instead of
  as "outside the profile". It is refused and never read by either field: a
  damaged or forged plate is re-encoded from the source, not edited.

### Changed

- `me sysw pack`: a `key:` record whose origin path has a `+`-signed component
  (`[fp/+48'/0'/0'/2']xpub…`) is now refused like any other malformed path.
  rust-bitcoin's path parser tolerated the sign; the SeedHammer device's does
  not, and the lockstep fixture (`testdata/record_class_vectors.json`, now 47
  rows) pins both that and an unhardened component of 2^31 on both sides
  (composer Stage 2 whole-diff review, C-1/I-1).

## [0.8.0] - 2026-09-02

### Added

- `me sysw pack`: three new record classes for the SeedHammer II composer —
  `key:` (a cosigner `[fingerprint/path]xpub`), `hash:` (a 32-byte sha256
  digest), `now:` (the pack time and optional height). Bodies are lowercase
  hex; a malformed body is refused with its own line, before any passphrase is
  printed. At most one `now:` per payload. When the records include a `key:`
  or `hash:` record and no `now:`, `pack` appends the pack time as a trailing
  `now:`; `--now` forces that onto any payload, `--no-now` suppresses it, and
  a supplied `now:` always wins — payloads without a composer record pack
  byte-identically to before. A sealed payload that gets a `now:` therefore
  carries its pack time in cleartext: the class is public by design, because
  the device reads the bound before any passphrase. `me sysw show` prints the
  three.
  `testdata/record_class_vectors.json` is the lockstep fixture (45 rows, one
  per §6a rule) the device's classifier is measured against (composer spec §12
  item 8).

- **The descriptor seam (S1+S3).** `me sysw pack --as md1` reads a wallet
  descriptor — a concrete descriptor, a BlueWallet `Key: value` export, a
  JSON `{"descriptor": …}` wrapper, or a bare extended key — as one whole
  document from `--in`/stdin, admits it through the §4 cascade measured
  against the SeedHammer device's own parser plus the §4.7 eight-conjunct
  predicate, and packs the BIP-388 decomposition as md1 text cards. Before
  packing it prints the §5.4 identification block: wallet id, receive
  address 0 (derived key-by-key, verified against an independent BIP-32
  oracle and the device on 91 constructed wallets), and a watch-only owner
  line. Every refusal is one of §6's rows, each with a named test
  asserting its text; `--as descriptor` shipped parked behind the window
  refusal (un-parked by the S2 entry below). The vector file is pinned
  byte-identical in the fork, and the cross-language gate runs for real
  under `ME_REQUIRE_GO=1`.
- `me`'s top-level NDEF converter now refers descriptor-shaped input to
  `me sysw pack --as <descriptor|md1>` instead of dead-ending (F-421).

- **`--as descriptor` end to end (S2, F-418).** `me sysw pack --as
  descriptor` packs §5.2's canonical re-encoded descriptor as ONE
  `Descriptor` record — admission first, the `multi` refusal permanent,
  the §5.4 identification block printed on every path. The pack path's
  §5.1 gate now keys on IDENTIFICATION rather than classification
  failure, so the choice block survives the new classifier arm;
  `sysw::classify` gains the `Descriptor` arm (delegating to the §5.2
  predicate, `host_admits`) and `--expect descriptor` accepts either
  carrier. `me sysw show` reports each `Descriptor` record with the
  §5.4 block (previously silent). §6's table is 35 rows post-S2 (the
  window row retired with the build state that produced it); the vector
  file regenerated ONCE — 72 rows, the `sysw_class` sample column
  replaced by an exhaustive derived classification rule asserted in
  both languages, sha `e7a4160c…` pinned byte-identical in the fork.
  Device side (fork `s2/descriptor-arm`): `sysw.Classify` gains the
  same predicate (§4 cascade narrowings + §4.7 conjuncts, ASCII-edge
  parity, key-material-scoped version check; 187-case parity probe, 0
  divergences), Wallet Policy consumes a `Descriptor` record straight
  to the descriptor screen (first execution of that admission cell,
  sim-walked), the short-fingerprint parse panic is fixed as Rust
  convergence, and F-426's `ypub` scan-door case lands (the sysw
  classifier stays host-exact; host widening is F-426's later cycle).
  F-423: bundle plates PACK — a card's strings share plates up to the
  measured fit (keyed single-sig 2→1, full 2-of-3 build 9→4; packed
  plates are TEXT ONLY, F-433).

### Acceptance (spec §11)

Items 1-5 are discharged by the suites (item 4's rows at the post-S2
count of 35; item 5's five-case matrix on the full-build truth table).
**Item 6 discharged 2026-08-29 on hardware**: firmware `bga0c1615`
flashed, a `--as descriptor` payload loaded and digest-authenticated,
and the Engrave Descriptor screen displayed the correct wallet with
the correct receive address, confirmed by the operator's eyes. F-423's
physical test plate remains its own follow-up.

## [0.7.0] - 2026-08-19

### Added

- `me bundle`'s checklist now **names the mk1 card each chunk plate belongs to**,
  so an operator cutting a 34-plate bundle can tell whose key is in front of
  them: `mk1 [aabbccdd/48'/0'/0'/2'] chunk 1/3`. Plates are emitted in
  `chunk_set_id` order, which is neither the order the cards were supplied in
  nor the order of the template's `@N` indices, so the bracket was previously
  the only missing link between a plate and a cosigner.
  - A `--privacy-preserving` card has no fingerprint by design and renders
    `[path 48'/0'/0'/2', no fingerprint]` — never a fabricated one.
  - Two *different* cards sharing one `(fingerprint, path)` — routine among
    privacy-preserving cosigners, who commonly all sit at the same path — take a
    trailing ` set 0x…` so their otherwise identical plates stay distinguishable.
    The scan is **per card**, not per plate.
- Manifest plates gained optional `card_fingerprint` / `card_path`, present on
  `mk1-chunk` plates only. Consumers of the Phase A schema are unaffected: both
  are omitted when absent.
- `scripts/build-preview.sh` builds the `me-preview` sidecar at the exact crate
  version, with `--check` to detect drift. The `-X main.version=` link flag
  previously existed only in release CI, so every version bump silently broke
  `me bundle --preview` from a checkout, and the fix was undiscoverable.

### Note

Releases 0.4.0, 0.5.0, 0.5.1 and 0.6.0 shipped without changelog entries; this
file jumps from 0.3.0 to 0.7.0. Their contents are recoverable from the git log
between the corresponding tags.

## [0.3.0] - 2026-06-16

### Added

- `me bundle --preview <dir>` (+ `--png`): faithful host-side SVG plate previews
  via the `me-preview` Go sidecar (pins SeedHammer v1.4.2 via a git submodule;
  replicates the SH2 engrave params + exact cubic-Bézier strokes). Renders only
  the public plates (md1 + mk1 chunks) — the ms1 secret plate is never rendered.
  The sidecar is version-checked against `me` (`me-preview --version` must match
  the crate version) and degrades gracefully when absent (manifest + checklist
  still emitted).
- Signed cross-platform release archives (minisign): `.github/workflows/release.yml`
  builds linux/macOS/windows `amd64` + linux/macOS `arm64` (windows/arm64
  unsupported), bundles `me` + `me-preview` + `minisign.pub` + `THIRD_PARTY_LICENSES`,
  and attaches a minisign-signed `SHA256SUMS`. See the README "Verifying releases"
  section.

## [0.2.0] - 2026-06-16

### Added

- `me bundle`: validates a wallet backup's public md1/mk1 strings, proves
  chunk-set integrity (catches dropped/reordered/duplicate/foreign chunks),
  emits a JSON manifest + guided plate checklist. Refuses ms1.

## [0.1.0]

### Added

- `me`: convert a single public md1/mk1 constellation string into an NFC NDEF
  payload for SeedHammer II. Refuses the secret ms1.
