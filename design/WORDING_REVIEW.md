# Wording review

User-visible texts, verbatim, for one later review. Append only.

## Demo page and CLI spine (mnemonic-engrave#130, landed 6620feae)

- W1 index.html checksum note: "A checksum alone shows that the file arrived intact — it does not show who made it. The releases linked here ship checksum files that are signed with minisign (the .minisig file beside each). The public key is in the toolkit README, under “Verifying your download”."
- W2 CLI_SPINE checksum note: "A checksum alone shows an intact download, not who made it. The releases linked here ship checksum files that are signed with minisign (the .minisig file beside each); the public key is in the toolkit README, under "Verifying your download". Do not overstate it to the room."
- W3 index.html john block: "john makes a short list of variants of the 3 roots: as-is, lowercased, upcased, capitalised, +1, +!, +year. Stock rulesets (--rules=Jumbo) generate thousands more."
- W4 CLI_SPINE john note: "Three roots and seven habits make a short list of variants: as-is, lowercased, upcased, capitalised, with a `1`, with a `!`, lowercased-plus-a-year. The stock rulesets (`--rules=Jumbo`, `--rules=Single`) generate thousands more on their own; the seven-line file just keeps this legible."
- W5 index.html flag: "`ms` and `mnemonic` take it, with the same meaning. `mt` accepts it and it changes nothing there. `md` and `mk` do not take it: they work with public keys, and stop with `unexpected argument` if you pass it."
- W6 CLI_SPINE flag: "Which tools take the flag — `ms` and `mnemonic` take `--allow-argv-secret`, with the same meaning. `mt` accepts it and it changes nothing there. `md` and `mk` do not take it: they work with public keys, and stop with `unexpected argument` if you pass it."
- W7 CLI_SPINE table: "accepted — past the uniqueness threshold (10 hex) for this space"
- W8 index.html repair: "Before you trust a repaired card, derive an address of the wallet with it and the wallet's keys and compare that address with one you already know."
- W9 CLI_SPINE repair: "Four characters wrong. It names every one and gives back a repaired string, which it marks UNVERIFIED. Before you trust a repaired card, derive an address of the wallet with it and the wallet's keys and compare that address with one you already know."
- W10 rehearse.sh: "john's list holds the right passphrase" / "john's list does not hold the right passphrase" / "no line 'satoshi'" / "repair warns that the correction is UNVERIFIED" / "repair warning"
- W11 index.html warning box: "Cards made by an earlier release. Today's mnemonic and md do not read md1 cards made by earlier releases, and the earlier programs do not read the new cards. Only md1 and mr1 cards of earlier releases are not read any more: mk1, ms1 and mt1 strings stay readable. A word card made from an mk1 card stays readable; one made from an old md1 card is refused. There is no converter.
  Keep the old card and the old program until the new card is made and checked. The install commands above overwrite md and mnemonic in the folder you run them in, so run them in another folder. Earlier releases also stay on their GitHub release pages.
  1. Read the old card with the earlier mnemonic and write down its descriptor: and first recv: lines: mnemonic restore --network <network> --md1 <string> --md1 <string> ..., one --md1 for each string of the card. A template card (one that holds no keys) needs more than that, including your seed and your key's path, and the earlier program can print another wallet if the path is left out: follow the full steps first. A single-key Taproot (BIP-86) card that holds its key is refused here with taproot tree has no script leaf; the card is good. Write down what md address --network <network> <string> <string> ... prints instead: md 0.24.0 or earlier for the old card, and today's md for the new card in step 3.
  2. Make the new card with today's release from the wallet itself: run bundle again with your seeds, or with each cosigner's xpub, fingerprint and origin path as its mk1 card states them, and with every choice you made the first time (network, scheme or descriptor, threshold and cosigner order, account, multisig path family, BIP-39 passphrase, and the template form if the old card was a template card).
  3. Check it: restore the new card with today's release and compare descriptor: and first recv: with the lines you wrote down. If they differ, the new card is for another wallet: do not use it, and keep the old one. For a template card this does not check the new mk1 cards: keep the old ones and compare the new mk1 strings with them (the unspendable-key Taproot wallets below differ).
  A Taproot wallet whose internal key nobody can spend with (for example tr-multi-a) also gets a new wallet-id and new mk1 strings. Write down the wallet-id the new bundle prints: the old one no longer matches.
  The full steps are in the toolkit changelog, under “md1 cards made by earlier releases are not read any more”. If you ever restored from a template card with an earlier release, the wallet it showed may not be the card’s wallet: follow “If you restored from a template card with an earlier release” in the same changelog, under “restore of a template card uses the paths the card carries”.
  On a SeedHammer II: no released firmware supports the new md1 and mr1 cards yet. It cannot read the md1 cards, and it does not refuse the mr1 cards but counts each chunk of a split card as a separate card, so do not load new mr1 cards on it. The md1 cards that released firmware makes are the earlier form: today's programs refuse them, and the Template-ID it shows for a Taproot wallet with no key-path key (such as zen-hodl) is not the one on this page. The device emulated above runs newer firmware that is not yet released."
- W12 CLI_SPINE 3b paragraph: "Cards made by an earlier release — say this if anyone in the room holds one. Today's `mnemonic` and `md` do not read `md1` cards made by earlier releases, and the earlier programs do not read the new cards. Only `md1` and `mr1` cards of earlier releases are not read any more: `mk1`, `ms1` and `mt1` strings stay readable. A word card made from an `mk1` card stays readable; one made from an old `md1` card is refused. There is no converter: keep the old card and the old program until the new card is made and checked. The install block above overwrites `md` and `mnemonic` in its folder; run it in another folder. The holder reads the old card with the earlier `mnemonic` and writes down `descriptor:` and `first recv:`, makes the new card with today's `bundle` from the wallet itself with every choice made the first time, then restores the new card and compares both lines. A single-key Taproot (BIP-86) card that holds its key is refused here with `taproot tree has no script leaf`; the card is good. Write down what `md address --network <network> <string> <string> ...` prints instead: `md` 0.24.0 or earlier for the old card, and today's `md` for the new card in step 3. A Taproot wallet whose internal key nobody can spend with (for example `tr-multi-a`) also gets a new wallet-id and new `mk1` strings. Write down the wallet-id the new `bundle` prints: the old one no longer matches. A template card (one that holds no keys) needs more care: follow the toolkit changelog, under "`md1` cards made by earlier releases are not read any more". If you ever restored from a template card with an earlier release, the wallet it showed may not be the card's wallet: follow "If you restored from a template card with an earlier release" in the same changelog, under "`restore` of a template card uses the paths the card carries". No released SeedHammer II firmware supports the new `md1` and `mr1` cards yet: it cannot read the `md1` cards, and it does not refuse the `mr1` cards but counts each chunk of a split card as a separate card, so do not load new `mr1` cards on it. The `md1` cards that released firmware makes are the earlier form: today's programs refuse them, and the Template-ID it shows for zen-hodl is not the one above. The emulator runs newer firmware that is not yet released."
- W13 I1 index.html: "The md1 cards that released firmware makes are the earlier form: today's programs refuse them, and the Template-ID it shows for a Taproot wallet with no key-path key (such as zen-hodl) is not the one on this page. The device emulated above runs newer firmware that is not yet released." CLI_SPINE: "The `md1` cards that released firmware makes are the earlier form: today's programs refuse them, and the Template-ID it shows for zen-hodl is not the one above. The emulator runs newer firmware that is not yet released."
- W14 I2 index.html and CLI_SPINE: "If you ever restored from a template card with an earlier release, the wallet it showed may not be the card’s wallet: follow “If you restored from a template card with an earlier release” in the same changelog, under “restore of a template card uses the paths the card carries”." index.html also: "The full steps are in the toolkit changelog, under “md1 cards made by earlier releases are not read any more”."
- W15 I3 index.html and CLI_SPINE: "A single-key Taproot (BIP-86) card that holds its key is refused here with taproot tree has no script leaf; the card is good. Write down what md address --network <network> <string> <string> ... prints instead: md 0.24.0 or earlier for the old card, and today's md for the new card in step 3."
- W16 I4 index.html and CLI_SPINE: "A Taproot wallet whose internal key nobody can spend with (for example tr-multi-a) also gets a new wallet-id and new mk1 strings. Write down the wallet-id the new bundle prints: the old one no longer matches."
- W17 M1 index.html: "For a template card this does not check the new mk1 cards: keep the old ones and compare the new mk1 strings with them (the unspendable-key Taproot wallets below differ)."
- W18 M2 CLI_SPINE: "The install block above overwrites `md` and `mnemonic` in its folder; run it in another folder."
- W19 N1 index.html and CLI_SPINE: "derive an address of the wallet with it and the wallet's keys"
- W20 N2 index.html: "every choice you made the first time (network, scheme or descriptor, threshold and cosigner order, account, multisig path family, BIP-39 passphrase, and the template form if the old card was a template card)"
- W21 N3 CLI_SPINE zen-hodl output (as md 0.25.0 prints it): "note: coordinators for this template (verified versions only; newer: unmeasured):" / "Liana 8.0-15.0: refuses (NUMS key path)" / "Nunchuk 2.1.1: unproven (a template has no keys, so no import can be claimed)" / "Bitcoin Core 24.2-25.2: refuses (miniscript under tr)" / "Bitcoin Core 26.0-31.1: unproven (a template has no keys, so no import can be claimed)" / "note: stdout is a keyless descriptor template (no keys)"
- W22 demo/sh2/build.sh: "submodule third_party/seedhammer is not checked out. From the repository root, run:" / "git submodule update --init third_party/seedhammer" / "== building from <path> at commit <commit>" / "unknown (not a git checkout)"

## Journeys: hashvault preimages, rcw regeneration, prose gate (branch fix/ci-journeys), PROPOSED

- J1 design/journeys/README.md and the hashvault PDF, PROPOSED: "The preimage X is the backup, not the phrase alone." / "Engrave the preimage's ms1 string. A phrase gives X back only with the method line and the hash kind beside it."
- J2 design/journeys/prose_gate.py refusal, PROPOSED: "REFUSED: the builder's prose does not match the transcript. It states:" / "Correct the sentence in the builder, or print the value in the transcript script."
- J3 rcw PDF, PROPOSED: "A refusal is one format's own limit. A file that was emitted has not been imported into any wallet app." / "Of those, 3 are the taproot form and 5 the segwit v0 form. Each refusal is that format's own limit; the text beside it is the tool's last error line." / "A preimage alone spends nothing, since every tier requires a signature. It is still handled like a seed: losing it closes its tier."
- J4 rcw transcript and PDF, PROPOSED: "No plate or record here carries any of this wallet's three preimages: keep each preimage (or its phrase, with the method sha256(phrase)) yourself, or tiers 1, 2 and 4 cannot be spent."
- J5 hashvault PDF, PROPOSED: "No signature covers a tier 4 spend: once it is broadcast, anyone who sees it before it is mined can copy preimage C and send the coins elsewhere. Once C is public, any other coin on an address already spent from can be taken the same way."
- J6 pathological and tr-pathological PDFs, PROPOSED: "Each of its four tiers is satisfiable by a single master" / "B alone: tier 3 (2-of-2 over @6-@7), after ~455 days, no word needed; and tier 2 (@4 and @5 of its 2-of-3) from 2030-01-01, with the word." / "survives losing any two seed plates, if you still have the secret word" / "from block 1,000,000 (not yet reached), and only with the secret word" / "falls to the theft of any one, given time; for master A the thief also needs the secret word"
- J7 hashvault PDF, decided 2026-12-24: "That preimage must be kept (this journey engraves no preimage plate and does not show how to make one). Whatever holds it is bearer access. That is the design, not an oversight — but it is the reason this wallet's backups are not all equal, and the reason the preimage wants a different hiding place from the key plates."

## me ndef (mnemonic-engrave#81)

- About: "Convert one public md1/mk1/mt1 string to an NFC NDEF payload (what bare `me` does)."
- Long help continuation: "`me ndef` and bare `me` are the same verb: every converter option means the same after either spelling. Reads the string from stdin or `--in`; refuses secret `ms1`. Exactly one output mode is required."
- EXIT_NDEF: "Exit status: 0 = done. 64 = bad command line. 101 = internal error. Otherwise the sum of: 2 an input is invalid or is ms1; 8 refused (unsafe output); 32 a file or stdout failed. Full legend: me --help."

## `me sysw pack` refuses a text: record the plate cannot carry (F-706, host half)

- F706-1 PROPOSED, `me sysw pack` stderr: "record <N>, as given (records count from 0) is a text: record whose character <M> (characters count from 1) is not one the SeedHammer II plate font can engrave. Use only printable ASCII (space to ~) and line breaks, then re-run."
- F706-2 PROPOSED, README: "A `text:` record may hold only printable ASCII and line feeds: the device's plate fonts draw no other character."

## SeedHammer: Astra's chain, the review's patch (seedhammer f619b1ee, #53), PROPOSED

- SH53-M2 PROPOSED, gui/singlesig_verify.go: was "Watch-only plates match the seed. The seed plate was not checked." now "Watch-only plates match the seed. This set has no seed plate."
- SH53-M3 PROPOSED, gui/template_engrave.go: was "For mnemonic restore keep the seed\nand one receive address or wallet ID." now "For mnemonic restore keep the seed\nand note one receive address."
- SH53-M4 PROPOSED, gui/composer_flow.go, refused preset, title "Time lock": "This template's time lock is before this payload was packed.\nPick another template, or choose \"Build my own paths\"." (replaces the advice "Choose a later height.")

## Wallet tie (mk1 version 1): me (finish-tie-step6-1225)

- TIE6-W1 md's words, `seating/ties.rs` (no card tied, one or several): ... Compare the first two addresses with ones you know before you trust it.
- TIE6-W2 md's words, `seating/ties.rs` (card names another wallet): ... Compare the first two addresses with ones you know before you trust it.
- TIE6-W3 md's words, `seating/ties.rs` (refusal ends): ... compare the first two addresses before you trust it. / Compare the first two addresses before you trust it.
- TIE6-W4 md's words, `seating/ties.rs` (too many cards, none tied): ... try <n> card(s) at a time and compare the first two addresses with ones you know.
- TIE6-W5 approved by the coordinator, `crates/me-cli/CHANGELOG.md`: With such a warning, addresses 0 and 1 are shown (not for an md1 with all its keys, which shows none). Every line that asks for a comparison asks for the first two addresses: `multi` in place of `sortedmulti` can share the first.
- TIE6-W6 approved by the coordinator; the paragraph around it is rewritten below, `README.md`: ... address 0 to compare with the wallet software (and address 1 when no card names a wallet, or a card names another one) ...
- TIE6-W7 ruled by the coordinator, `descriptor/identify.rs`: `address 1: <a>`
- TIE6-W8 ruled by the coordinator (verbatim ending), `descriptor/identify.rs`: compare against your wallet software's first two receive addresses before engraving.
- TIE6-W9 ruled by the coordinator (verbatim), `descriptor/identify.rs`: wallet-id: none -- this wallet has no md1 policy form; identify it by the checksum in the descriptor line and by addresses 0 and 1.
- TIE6-W10 ruled by the coordinator (the change); words mine, `crates/me-cli/CHANGELOG.md`: **`me sysw pack` of a descriptor shows the first two receive addresses** (`address 0:` and `address 1:`) and asks for both to be compared; before, it showed address 0 alone, and `wsh(multi(…))` and `wsh(sortedmulti(…))` of the same keys can share that one. A wallet with no wildcard has one address and is shown as before. The line `wallet-id: none` says "by addresses 0 and 1".
- TIE6-W11 ruled by the coordinator (the change); words mine, `README.md`, `me sysw pack`: ... `me` prints the wallet it read from it, with its first two receive addresses (one, for a wallet with no wildcard) to compare with the wallet software before you engrave.
- TIE6-W12 ruled by the coordinator (mend it); words mine, `README.md`, `me bundle`: For a backup it prints on stderr what `md address --from-mk1` says about the cards. With a key-less md1: the id of the wallet that the keys make and which key cards name it, each key card that names no wallet or another one, address 0 to compare with the wallet software (and address 1 when no key card names a wallet, or one names another one), and a spend path that needs no key or could not be checked. Where key cards name a wallet and none of them names the one these keys make, nothing is written (exit 8, no flag). With an md1 that carries all its keys there is no wallet line and no address: only each mk1 card given that names no wallet or another one, and the spend-path warnings.
- TIE6-W13 ruled by the coordinator (the change where it is a proof); words mine, `demo/sh2` (`index.html`, `CLI_SPINE.md`): Before you trust a repaired card, derive the first two receive addresses of the wallet with it and the wallet's keys, and compare them with ones you already know.
- TIE6-W14 ruled by the coordinator; words mine, `design/SPEC_descriptor_input.md` 5.4: amendment of 2026-12-25: two addresses; one for a wallet with no wildcard; never one of two

## Wallet tie: SeedHammer rows (join-tie-step5-1225, repo seedhammer)

- TIE5-W1 approved, `gui/wallet_tie.go` (G2): Key card <id> names another wallet. Compare the first two addresses with ones you know.
- TIE5-W2 approved, `gui/wallet_policy.go` (G3): These key cards are not of one wallet. A card of another wallet may be among them. Check them, or continue without address proof and compare the first two addresses on your computer before you trust it.
- TIE5-W3 approved, `gui/wallet_policy.go` (slots without a card): Some slots have no key card yet. Gather one card per slot, or skip and continue without address proof, and compare the first two addresses on your computer.
- TIE5-W4 approved, `gui/template_engrave.go`: Note the first two receive addresses from your wallet app, to check a restore.
- TIE5-W5 approved, `gui/composer_copy.go`: Nothing outside this device has checked this policy. Before you fund it, restore these plates in your coordinator and compare your own first two receive addresses.
- TIE5-W6 approved, `gui/multisig_build.go`: ... own first two receive addresses.
- TIE5-W7 approved, `gui/multisig.go` (I-3 of the review): This seed is not a cosigner of the supplied policy. Check the words, the passphrase (mistyped or left out), and that the policy card is not of another wallet.
- TIE5-W8 PROPOSED (main's sentence without its half on one address), `gui/template_engrave.go`: For mnemonic restore keep the seed.
- TIE5-W9 PROPOSED (main's first half, the approved second half), `gui/composer_copy.go` (keyless): Nothing outside this device has checked this template. It has no keys, so it has no addresses. On your computer, use a current md and run md inspect on its md1 strings and compare the Template-ID. Before you fund the wallet, restore it with its key cards and compare the first two receive addresses.

## SeedHammer fold (fold-sh-1225, repo seedhammer): approved by the coordinator

W6 and W7 as the code has them after the review.

| id | screen | text |
|---|---|---|
| SHFOLD-W1 | transaction, signed and unsigned | "WARNING: Input 0 is signed with SIGHASH_NONE, not with SIGHASH_ALL." ("Inputs 0 and 2 are ..."; SIGHASH_SINGLE and the three with ANYONECANPAY alike) |
| SHFOLD-W2 | the same, one sentence for each type | NONE: "Others can change where the money goes, unless another signature in the transaction fixes the outputs." SINGLE: "That fixes only the output with the same number as the input. Others can change or add other outputs, unless another signature in the transaction fixes them." ALL, ANYONECANPAY: "Others can add or change other inputs, unless another signature in the transaction fixes them." NONE, ANYONECANPAY: "Others can take the coin of that input and send it to themselves, unless another signature on the same input fixes the outputs." SINGLE, ANYONECANPAY: "That fixes only the output with the same number as the input. Others can use the coin of that input in another transaction, unless another signature on the same input fixes all outputs." |
| SHFOLD-W3 | the same, a hash type that is none | "... signed with the undefined hash type 0x05, not with SIGHASH_ALL." and "That is no hash type of Bitcoin: no node will pass it on, and this device cannot say what others can change." |
| SHFOLD-W4 | the same, last line | "If you did not choose that, sign the transaction again in your wallet with SIGHASH_ALL." |
| SHFOLD-W5 | both consents | "warning: @1's path 48'/1'/0'/2' is a test-network path, and this wallet is for mainnet. A signer or recovery tool that looks only at mainnet paths will not find coins sent here." (the words of `md`) |
| SHFOLD-W6 | inspect, a key twice | "Wallet refused", "Slots @0 and @1 hold the same key. This policy names 2 cosigners but one of them holds two seats." (the words of Engrave Wallet Policy) |
| SHFOLD-W7 | a set stopped before a plate was started | "Stopped at plate 2 of 5. A partial set does not carry the whole transaction." "Plate 2 was not cut. A blank in the machine can be used." "A re-run cuts the same plates byte for byte, starting at plate 1." |
| SHFOLD-W8 | SLIP-39 shares | lead "... engrave its shares verbatim, one share at a time.", row "Engrave 1st share" (README too) |
| SHFOLD-W9 | template warning of Build Policy | without "or the descriptor on the restore doc," |
| SHFOLD-W10 | seat refusal, a foreign card | "These key cards are not of one wallet. A card of another wallet may be among them. Check them. To go on without address proof, start again with the policy card alone, and compare the first two addresses on your computer before you trust it." |
| SHFOLD-W11 | seat refusal, a card missing | "Some slots have no key card yet. Gather one card per slot. To go on without address proof, start again with the policy card alone, and compare the first two addresses on your computer." |
| SHFOLD-W12 | verify address | "Hold the address tag to the reader." |
| SHFOLD-W13 | Build Policy, no cards in the payload | "This program takes key cards from a payload only: pack them on the host with `me sysw pack`, load the payload, then build." |
| SHFOLD-W14 | long warning | an arrow in place of the hold mark until the last line was on the screen |
| SHFOLD-W15 | version stamp | 12 digits of the commit; "-dirty" also for a file git does not know |
| SHFOLD-W16 | plate of one chunk | "Part 1 of 3 of a card. The wallet was not checked. Choose action" |
| SHFOLD-W17 | unsigned transaction | "Signing keeps this txid only / if every input is native / segwit or taproot." |

## First me batch (build-me-batch-1225): approved by the coordinator

| Text | Where |
|---|---|
| `` warning: `me` cannot see how many signatures input N needs. It holds K signature(s), and the script that says how many are needed is in the coin it spends. If that script needs more, the input is half-signed and no node will accept this transaction. To find out, run `mt inspect` on the transaction with a node that has the coin, or on its finalized PSBT: it warns if the input is half-signed. `` | `pack` (stderr), `show` |
| `me: warning: file permissions not restricted on this filesystem; protect the --out file` | every written file but a wipe image |
| `N words of the BIP-39 English list, but their checksum does not hold: a word is wrong, or words have changed places. Compare each word and its place with your backup. Do not try words until one fits: another phrase whose checksum holds is another wallet.` | `pack` refusal |
| `` Give the transaction's own hex and nothing else after `tx:`: write the letters A to F small, and take out any other character. Or make the record with `mt encode --qr`. `` | `pack` refusal of a `tx:` body |
| `` Put `Derivation: <path>` above the first cosigner line, or, where the cosigners have different paths, `Derivation: <path>` above each cosigner's line. `` | setup file, no path |
| `` it gives two different `Derivation:` paths with no cosigner line between them. Put each path above the cosigner lines it is for `` | setup file |
| `` it holds a PRIVATE extended key, and whoever has that can spend. `me` packs public keys only. Export the public descriptor from your wallet software `` | descriptor, file, bare key |
| `` it holds a SEED (its `seed:` line), and whoever has that can spend. `me` takes the setup file that holds public keys only: in BlueWallet it is "Export Coordination Setup" `` | setup file |
| `` This {descriptor,file} has a `ypub` key. The same key as `xpub` is `…`: put that in its place and leave the rest of the {descriptor,file} as it is `` | descriptor, file |
| `Input 0 holds 1 signature.` / `Inputs 0, 3 and 4 hold 1 signature each.` / `This device cannot tell if` / `more are needed.` | device, review |
| `The plate will also say:` | device, review |
| `MAY BE HALF-SIGNED - CHECK WITH mt inspect` | device, both plate kinds |
| `raw bitcoin tx, N bytes, ...` and `check it, then broadcast` | device, QR legend with the reserve |
| `<key>`, `<fingerprint>`, `…` in place of text that is not public | all refusals of a wallet file |

## First me batch, review (review-me-batch-1225): approved by the coordinator

| Text | Where |
|---|---|
| `it gives a path with no cosigner line below it. A path is for the cosigner lines below it: put each path above the cosigner lines it is for` | setup file, `pack` refusal |
| `…` in place of a name, label, `Policy:` or `Format:` value, field name or path that looks like a key or a phrase | refusals and the label warning of a wallet file |

## Second me batch (build-me-batch2-1225): approved by the coordinator

| Text | Where |
|---|---|
| `me: to load it, with the machine in BOOTSEL:` with the erase and load lines, then `Erase first: a load writes only this payload's own bytes, so the end of an older, longer payload stays in flash. If the older one was packed with --no-passphrase, that end can hold a seed in clear.` | `sysw pack` |
| `It fills the whole region, so nothing of an older payload stays.` | `sysw pack --region` |
| `me: to wipe the region with it, with the machine in BOOTSEL:` | `sysw wipe` |
| `Wipe before you load: a load writes only this payload's own bytes, so the end of an older, longer payload stays in flash.` | `seal` |
| `me: N bytes follow the container in this file (0xFF padding at the end not counted). They are no part of the payload, and the device does not read them. In an image read back from the machine they are the rest of an older, longer payload, and can hold a seed in clear: erase the region before you load a new one.` | `sysw show` |
| `payload: <field> must be zero when nothing is encrypted` | `me` and the device |
| `now: must be <seconds>[,<height>] in range, without zeros in front` | `sysw pack` |
| `record N (records count from 0) is B bytes long, and a section of a payload holds at most 32734. One record cannot be split, so it does not fit.` / `these records are too long for one payload: a section caps at 32734 bytes. Split them across two payloads, with all strings of a card in the same one.` | `sysw pack` |
| `me: note — record 1 is the same as record 0 (records count from 0), so the payload holds it twice. If you did not mean that, leave one of them out.` | `sysw pack` |
| `The passphrase above opens nothing: cross it out.`, on more roads | `sysw pack` |
| `me: cannot write the output: the program that was to read it has closed the pipe, so no payload arrived` | `sysw pack`, `wipe`, exit 32 |
| `No flag takes a passphrase, and nothing was read or written. If you typed one on this command line, it is in your shell's history now: do not use it.` with the way out and the history recipe | a typed `--passphrase` |
| `me: --passphrase-ask reads the passphrase at a terminal, and there is none here. Run the command in a terminal, or leave the flag out and me makes a passphrase` | `sysw pack` |
| `what it says of itself: me sysw show FILE` where there is no digest | `sysw pack` |
| `me: WARNING — others on this computer can read the file the manifest went to (mode 0644). It names the wallet's public keys: whoever has them sees its addresses and balance, and cannot spend. ...` | `bundle` |
| `string N of M is missing`; `me: note — the md1 card on line L is the same as the one on line F, so its plate is counted twice. If you did not mean that, give it once.` | `bundle` |
| `me: the --preview directory does not exist or is not a directory. Make it first (mkdir), then run the command again` | `bundle --preview` |
| `this is a testnet key without a script around it, and a testnet key does not say which script its wallet uses. ... another script is another wallet.` | `sysw pack --as` |
| `The key of another cosigner is missing: export the wallet description again, or put that key in place of one of the two. Do not only take one out: with fewer keys it is another wallet, with other addresses.` | a key named twice |
| `unsigned, its signatures were stripped in transit, or its signer could not sign that input and wrote the script alone. ... An input that waits for a timelock must have its sequence number set before it is signed.` | an unsigned `tx:` |
| `INCOMPLETE`, `NOT FULLY SIGNED`, `FAULTY` for an mt1 set | `sysw show` |
| `cut-release: ... pins <codec> at <12>, which no released <cli> or <codec> holds; release that first, so that a released tool makes the cards that me reads` | `cut-release.sh` |

## Second me batch, review (review-me-batch2-1225): approved by the coordinator

| Text | Where |
|---|---|
| `warning: input 1 is signed with SIGHASH_NONE, not with SIGHASH_ALL. Others can change where the money goes, unless another signature in the transaction fixes the outputs. If you did not choose that, sign the transaction again in your wallet with SIGHASH_ALL.` | `sysw pack`, `sysw show` |
| SINGLE: `That fixes only the output with the same number as the input. Others can change or add other outputs, unless another signature in the transaction fixes them.` | same |
| ALL\|ANYONECANPAY: `Others can add or change other inputs, unless another signature in the transaction fixes them.` | same |
| NONE\|ANYONECANPAY: `Others can take the coin of that input and send it to themselves, unless another signature on the same input fixes the outputs.` | same |
| SINGLE\|ANYONECANPAY: `That fixes only the output with the same number as the input. Others can use the coin of that input in another transaction, unless another signature on the same input fixes all outputs.` | same |
| Undefined type: `That is no hash type of Bitcoin: no node will pass it on, and me cannot say what others can change.` | same |
| `(The zsh and bash recipes take out EVERY command with VERB in it, not just the leaked one.)` | history recipe |
| `Then run history and look: the secret must be gone. If it still stands in a line without VERB (an alias or a variable), run the recipe again with a word of that line that is not secret between its two \b.` | history recipe |
| `load:  picotool load --verify FILE -t uf2   (machine in BOOTSEL)`, for a name without `.uf2` | `seal` |
| `No flag takes a passphrase, ...`, now also for `--pasphrase`, `--pwd`, `--passphrase-ask=...` | `sysw pack`, `seal` |

## SeedHammer batch (build and finish of sh-batch-1226, repo seedhammer): approved by the coordinator

| id | screen | text |
|---|---|---|
| SHB26-W1 | every road, a bare sh() card over 520 bytes | "This md1 is a script of more than 520 bytes, so money sent to it can never be spent. Do not use it." |
| SHB26-W2 | scan of a wallet file, title | "Paths on the plate" |
| SHB26-W3 | the same, first line | "Compare these paths with your wallet before you engrave." |
| SHB26-W4 | the same, one line for each key | "Key 1: [fingerprint/path]" |

## Same-key batch (build and review of hosts-same-key-1226, pull request 154): approved by the coordinator

| id | screen | text |
|---|---|---|
| SKY26-W1 | an md1 card (existing frame, new reason) | `this md1 card is no backup, because md restores no wallet from it: (codec sentence). Send no money to this wallet; ...` |
| SKY26-W2 | key cards (existing frame, new reason) | `(card) and (card) give the same key at the same address` |
| SKY26-W3 | `sysw show`, new | `raw transaction, NOT CHECKED whether it is fully signed: input 0 does not say how many signatures it needs — txid ...` |
| SKY26-W4 | a wallet, new (as the device's ruled line) | `paths: compare these paths with your wallet before you engrave.` / `key 0: [fingerprint/path]` |
| SKY26-W5 | setup file, new | ``cosigner `x` has a path of 3 step(s) and a key of depth 4, so this is not the path of this key. Put each path above the cosigner lines it is for, or export the file again`` |
| SKY26-W6 | setup file, new | ``cosigner `x` has a fingerprint or a path that is not the one its key holds. Export the file again`` |
| SKY26-W7 | `sysw pack --as md1`, one xpub at two branches, `sortedmulti` | ``no md1 card can hold this wallet: keys 0 and 1 are one extended public key at two branches, `<0;1>/*` and `<2;3>/*`, and md restores no wallet from such a card. The wallet itself is good. `me sysw pack --as descriptor` takes it. Keep the descriptor text itself too, whole and with its `#` checksum.`` |
| SKY26-W8 | the same, `multi` | ``... The wallet itself is good. No command of `me` packs it, because only `--as md1` takes a `multi`. Keep the descriptor text itself, whole and with its `#` checksum.`` |
| SKY26-W9 | `bundle`, `sysw pack`, `seal`, `hash`, `sysw show`, such a card | ``this md1 card is no backup, because md restores no wallet from it: its keys @0 and @1 are one extended public key at two branches, <0;1>/* and <2;3>/*, and no md1 card can hold such a wallet. The wallet itself is good. Keep its descriptor text, as the wallet software exports it, whole and with its `#` checksum; and keep this card until you have that text.`` (only where it is true, also:) ``` `me sysw pack --as descriptor` makes a payload from that text.``` |
| SKY26-W10 | the same commands, a card with keys that uses one placeholder in two places | ``this md1 card is no backup, because md restores no wallet from it: the policy uses key @0 in more than one place. For a new wallet, give each place its own key (another account of the same signer will do) and make the md1 card and every mk1 card again. For a wallet that exists, keep the descriptor that the wallet software exports: these cards do not restore it.`` |

## The set number from the wtxid (2026-12-27; `me`, and repo seedhammer)

| id | screen | text | status |
|---|---|---|---|
| MTW-1 | `sysw pack`, a set with another number | `The set is complete and parses, and the transaction's wtxid is <wtxid>, whose top 20 bits are <5 hex> -- not the <5 hex> every string declares. A string is wrong, or these strings are of different signings, or an old mt made them. Run mt verify on them.` | PROPOSED |
| MTW-2 | `sysw pack`, every `mt1` set that does not confirm | `mt1 set <5 hex> (records ..., as given; records count from 0) did NOT confirm as one signed transaction, so nothing was written. A plate is cut only from one whole, signed transaction.` then the reason | PROPOSED |
| MTW-3 | `sysw pack`, an unsigned `tx:` record or `mt1` set, last sentence | `An input that spends a pay-to-anchor output needs no signature: give the transaction that made that output with --parent. An input that a timelock or a preimage alone unlocks is refused too: me cannot tell it from an unsigned one.` | PROPOSED |
| MTW-4 | `--expect`, every kind | `but the set does not confirm` / `A set that does not confirm is not a backup: it passes every checksum it carries and still cannot be restored from.` | PROPOSED |
| MTW-5 | SeedHammer, picker, two signings of one payment | `SIGNED COPY D5717C03`, then size and strings as before | PROPOSED |
| MTW-6 | `sysw show`, such a set, or an unsigned `tx:`, of an older `me` | `unconfirmed — do not cut it` / `An older me packed it.` | PROPOSED |
| MTW-7 | SeedHammer, such a candidate, title | `Not Engraved` | PROPOSED |
| MTW-8 | the same, a string missing | `Missing: strings 4, 5 and 6 of 6. Load the whole set.` / `6 of 8 strings are missing. Load the whole set.` | PROPOSED |
| MTW-9 | the same, two copies that differ | `Two different copies of strings 4 and 5 of 6. Leave out the wrong ones.` / `6 of 8 strings are here twice and differ. Leave out the wrong ones.` | PROPOSED |
| MTW-10 | the same, not signed, `mt1` and `tx:` | `Not every input is fully signed, so this is not engraved. An input that spends a pay-to-anchor output needs no signature: pack it with `me sysw pack --parent`. Otherwise export the finished transaction from your wallet and encode it again.` / `Input 0 is not fully signed, so this is not engraved. An input that spends a pay-to-anchor output needs no signature: pack it with `me sysw pack --parent`. Otherwise export the finished transaction from your wallet and pack it again.` | PROPOSED |
| MTW-11 | the same, any other fault | ``The strings do not make the transaction that their set number names. A string is wrong, or they are of different signings, or an old `mt` made them. Check them with `mt verify`.`` | PROPOSED |
| MTW-12 | `sysw pack`, two copies of one string that differ | ``... Run `mt verify` on them: it names a string that is here in two copies. Leave out the wrong copy, or make the strings again with `mt encode`.`` | PROPOSED |
| MTW-13 | `--expect transaction`, no such record | ``A `tx:` record that is not one fully signed transaction does not count: run this without --expect to see why.`` | PROPOSED |
| MTW-14 | `sysw pack --help` | `2 an input is invalid, or an mt1 set or a transaction is not whole or not fully signed` / `... whose shortened lines are not self-verifying and are refused here — or nothing is written (exit 2).` | PROPOSED |
| MTW-15 | `sysw pack --parent -` | `--parent takes a file, not standard input. Save the raw hex of that transaction to a file and name it.` | PROPOSED |
| MTW-16 | `sysw pack --parent`, a file that is none | ``cannot read the --parent file: <why>`` / ``the --parent file is not one raw transaction in hex, signed or not. With Bitcoin Core: `bitcoin-cli getrawtransaction <txid>` for one that is sent, or the `hex` field of the answer that signed it.`` | PROPOSED |
| MTW-17 | `sysw pack`, a parent that proves nothing | `record <n> (records count from 0; those of --parent stand last) is a parent transaction, and no empty input of a payment here spends a pay-to-anchor output of it. Give the transaction whose id that input names, or leave --parent out.` | PROPOSED |
| MTW-18 | `sysw pack`, a `parent:` record that is none | ``record <n>, as given (records count from 0) begins `parent:` and its body is hex, but the transaction holds witnesses, which such a record leaves out. Leave the record out and give the file of that transaction with --parent: me makes the record.`` / `... but the bytes are not one serialized Bitcoin transaction (<why>). ...` | PROPOSED |
| MTW-19 | `sysw pack`, the list of records | `parent transaction (parent:), <n> bytes, not cut` | PROPOSED |
| MTW-20 | `sysw show`, a payment | ``input <n> spends a pay-to-anchor output and needs no signature: a `parent:` record here proves it`` | PROPOSED |
| MTW-21 | `sysw show`, the parent | `parent transaction (parent:) — txid <txid>; it is proof for another record, and no plate is cut from it` | PROPOSED |
| MTW-22 | SeedHammer, a payload without a transaction, the name of the class | `parent transaction` | PROPOSED |
| MTW-23 | `sysw pack --parent`, the same file as `--out` | `the --out file and a --parent file are the same file (the same path, a symlink or a hard link), and me does not write into a file it reads its input from. Write to a new name.` | PROPOSED |
| MTW-24 | `sysw pack --parent`, a parent with an empty input | `warning: the --parent transaction <txid> is perhaps not signed: its input <n> is empty. Where such an input spends a pay-to-anchor output, nothing is missing. Where it spends a legacy or a nested segwit coin, signing it gives the transaction another id, and the payment that spends it can then never be sent: sign the parent first, build and sign the payment on the signed one, and give the signed file. Where it spends a native segwit or taproot coin, the id stays as it is.` | PROPOSED |
| MTW-25 | `sysw pack` and `sysw show`, a payment that a `parent:` record proves | ``warning: input <n> spends a pay-to-anchor output, so this transaction can only be sent after the parent that made it, or together with it. The `parent:` record is not cut and may lack the signatures: keep the parent too, signed, until it is in a block.`` | PROPOSED |
| MTW-26 | `sysw pack`, after a refusal for an empty input, where a `parent:` record is there | ``input <n> spends output <m> of the transaction <txid>, and no `parent:` record here shows that output to be a pay-to-anchor one.`` / `input <n> spends an output that an input before it spends too, which no node takes.` | PROPOSED |
| MTW-27 | a `parent:` record on argv | ``record <n>, as given (records count from 0), is a `parent:` record on ARGV. ... It can hold the signatures of a transaction -- anyone who can read it could broadcast that ...`` with `me sysw pack --in payment.txt --parent parent.hex --out p.bin` as the private way | PROPOSED |

## 2026-12-31: passphrase edge read (pull request 169, merge c5881139; coordinator/agent-reports/finish-passphrase-group-1231.md, fold-passphrase-review-1231.md; Claude Sonnet 5.6 claude-sonnet-5-6)

| id | screen | text | status |
|---|---|---|---|
| PE1231-ME1 | `me sysw pack`, refusal ending | `give --passphrase-exact, here and every time this passphrase is read.` | to review |
| PE1231-ME2 | me-cli CHANGELOG | `The refusal of a pass: record with a space at an end now says that --passphrase-exact is needed every time the passphrase is read: the programs that read it remove such a space without the flag.` | to review |
