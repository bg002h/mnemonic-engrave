# Operator journeys

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

Regenerate `transcript_hashvault.sh` first. Both `transcript_pathological.sh` and
`transcript_tr_pathological.sh` use its plates as the wrong-wallet control during restore.

End-to-end walkthroughs of backing up a wallet with the constellation: host CLIs,
the firmware GUI in the emulator, and the plates that come out.

**Nothing in these documents is illustrative.** Every CLI block is the
transcript script's real stdout+stderr with its actual exit code, every
screenshot is the emulator's own 480×320 framebuffer, and every plate image is a
real render — from `me bundle --preview`, or from the engrave overlay the
emulator draws from the driver's step stream.

## The documents

| file | subject | delivery |
| --- | --- | --- |
| `SeedHammer-II-pathological-wallet-journey.pdf` | the constellation's **pathological example** — 11 keys, all four Bitcoin timelock kinds, a sha256 hashlock | typed on the device, **no NFC** |
| `SeedHammer-II-operator-journey.pdf` | a 5-of-12 `wsh(multi(…))` | NFC attempted; see below |
| `SeedHammer-II-load-payload-journey.pdf` | not a wallet — the **systemwide payload**: pack it, write it to `0x10D00000`, compare the digest across the air gap, use it, unload it, wipe it | host CLI + emulator |
| `SeedHammer-II-wallet-policy-journey.pdf` | a wallet **someone else built** — a depth-2 taproot script tree, gathered over NFC and PROVED before engraving | host CLI + emulator, 8 md1 chunks over NFC |
| `SeedHammer-II-tr-pathological-journey.pdf` | the **taproot pathological wallet** — the four-tier degrading vault as a depth-3 taproot tree, 11 cosigners across 3 masters | host CLI + emulator, 24 md1 chunks over NFC |
| `SeedHammer-II-composer-journey.pdf` | a wallet **built on the device** — the Wallet Policy composer: paths, a wait, a hashlock, keys seated from a systemwide payload, proved and engraved; plus the key-less template plate | host CLI + emulator, a `key:`/`hash:`/`now:`/seed payload |

For **Backup Wallet → 12 WORDS**, see [the typed-word screen on page 14](SeedHammer-II-pathological-wallet-journey.pdf#page=14). The operator journey selects M*1 STRING instead. Both routes start at the same picker.

Set `JOURNEY_ROOT` to the parent of your sibling repository checkouts to
run the host scripts against those builds. The default is
`/scratch/code/shibboleth`. Explicit per-tool overrides still take precedence.

Each has a matching `transcript*.sh` (regenerates every CLI block),
`build_pdf*.py` (regenerates the PDF from the artifacts) and `inputs*/` (the
files the operator supplies).

### The Wallet Policy journey CHECKS itself (2026-08-20)

The other three documents record what happened; this one records an
**agreement**, and the capture refuses to finish without it.

`capture_walletpolicy.py` reads the host's wallet id and addresses out of
`out/walletpolicy.*` and hands them to `cmd/emu/shots_walletpolicy.js`, which
throws if the emulator's consent screen does not contain them. So the document
cannot show a device agreeing with a host unless it did — two implementations,
in two languages, from the same four xpubs.

**The negative control was run**: corrupting one character of one expected
address fails the capture with *"the device's proof does not match the host's"*.
A comparison that has never been made to fail is not evidence.

### The composer journey CHECKS ITSELF, and found two device defects first (2026-09-03)

`transcript_composer.sh` mints the host oracle (`md compose`/`encode`/`inspect`/
`address`, `me sysw pack`/`show`, `mk encode`; 27 exit-code-bearing gates) and
`capture_composer.py --arm keyed|keyless|both` drives `cmd/emu/shots_composer.js`,
which is handed the digest, both ids, the wallet tie, the four addresses and every
engraved string and throws on any disagreement. Rows are tapped where the
layout draws them (`shTargets()` reads the frame's hit regions; the walk injects
no button the machine lacks). Two things this one does that its siblings did
not:

- **The negative control attributes its failure.** `--prove-it-can-fail` exits 0
  only when the walk's failure NAMES the corrupted address; a walk that dies
  earlier is reported INCONCLUSIVE (the review found the first version accepted
  any failure).
- **The comparison is byte-for-byte because verification cannot be.** The
  device is chunk-form-always and a short template encodes unchunked on the
  host by default; `md verify` accepts both. The plan's first draft pinned the
  wrong form; only the byte comparison could tell.

Before the walk could run, it found W-2 (the composer's pick lists had no touch
targets, so only a page's first row was selectable on the device) and, from
its own screenshots, W-3 (the Template-ID's last digits drawn under the Back
button). Both are fixed on the fork and recorded in
`design/S4_journey_walk_2026-09-02.md`.

```
bash transcript_composer.sh > transcript_composer.txt 2>&1
python3 capture_composer.py --arm both
python3 capture_composer.py --arm keyed --prove-it-can-fail
python3 build_pdf_composer.py
```

### The taproot pathological journey (2026-08-21)

The same machinery on the hardest wallet the constellation describes, and the
two documents are worth reading in that order — the wallet-policy one
establishes the method, this one is what the method was for.

**It could not have been written a day earlier.** Every leaf of this policy is
`and_v(v:…)` wrapping a timelock or hashlock, and the device's tap-leaf reader
named only `pk`/`multi_a`/`sortedmulti_a` — it returned *zero* leaves and the
consent screen read "Complex policy — display only" while the host derived the
same addresses fine. F-214.

Three things this one does that its predecessor did not:

- **The negative control is a COMMAND.**
  `python3 capture_tr_pathological.py --prove-it-can-fail` corrupts one
  character of one expected address and exits 0 only if the walk caught it. The
  sibling's was run once by hand and remembered.
- **Absence assertions.** The walk rejects "display only" / "no addresses" /
  "can't derive" outright, so the device cannot pass by refusing politely —
  which is precisely what a F-214 regression would look like.
- **`md verify`, not a `md decode` diff, for the round trip.** Decode renders
  per-key origins *away*, so the decoded text is well-formed, missing the field
  a signer needs, and re-encodes to a *different card* (F-219). An equality
  built on it would either fail on a correct plate or be weakened until it
  passed.

It also has **its own `out/tr-pathological/` subtree**, because the two wallet
journeys previously shared `out/` and either could overwrite the other's
intermediates — after which the second "passes" against the first's artifacts.

### Which shape to use for a degrading vault (2026-08-21)

Four lens reviews compared the two forms of this wallet
(`design/agent-reports/REVIEW_pathological_lens*.md`). The recommendation is
**`tr(NUMS,{…})`**, and the reasoning is worth keeping because most of the
apparent gap turned out not to be real.

**Backup parity is now exact.** The wsh card used to restore 3 of 11 keys and the
tr card 11 of 11 — but that was a `--path` accident, not a property of either
wrapper. With per-key origins written into the template, the wsh card carries all
eleven true origins, costs **one extra chunk**, and keeps an **identical
template-id** so the existing key plates still bind. Measured, then engraved: this
journey now does exactly that.

**The remaining margin is intrinsic and on-chain.** A `wsh` spend from any tier
publishes the whole remaining weakening schedule; `tr` reveals only the leaf that
was exercised. Deep-tier witnesses are roughly half the weight.

**What would flip it:** if heirs must restore with generic third-party tools and
no constellation binary, `wsh` with inline origins is the conservative pick —
support for taproot script-path descriptors is thinner in the wild.

---

### The seating walk (2026-08-21) — not a document, a gate

`capture_seating.py` drives D3's first half on the device: a **keyless
template** gathered with its **mk1 key cards**, seated by declared origin, and
the addresses read off the consent screen. It produces no PDF — it is a gate,
run like a test:

```sh
python3 make_seating_fixture.py     # mints the template, the key cards and the truth
python3 capture_seating.py          # the happy arm
python3 capture_seating.py --prove-refusal   # the refusal arm
```

**The cards are presented in reverse order on purpose.** Seating is by
declaration, never by gather order, and a fixture in slot order would not notice
if that stopped being true.

**The refusal cards are minted, not corrupted**, and that is a measured finding:
mk1 carries a BCH checksum, so a mangled card is dropped at the *scanner* and
never reaches seating (the gather tally stayed at 0 key cards). They hold the
right keys at the right places, and every one names another wallet, so only the
tie can tell. The arm asserts the device says so **in words** and shows **no
address**.

Three things this run measured that no reading would have:

- **The tally counts CARDS, not chunks.** A card's intermediate chunks draw
  nothing, so a walk that waits for the count to move per chunk hangs forever on
  chunk 1 of 8. A dropped chunk is still caught — the set never completes.
- **NFC records carry no spaces.** `md encode` prints codex32 in five-character
  groups for a human reading a plate; presenting that verbatim fails with
  *"character '1' not in codex32 alphabet"*, which reads like a corrupt card
  rather than a formatting mismatch.
- **The fingerprints are part of the wallet identity.** Same template, same four
  xpubs, same origin, without `--fingerprint`: a 7-chunk set with a *different*
  `wallet-policy-id`. The template id is unchanged, being key-stable.

### Which wallet is "pathological"

The 5-of-12 document was written first, against the wrong wallet. `CORPUS.md`'s
C6 "pathological deeply-nested miniscript" entry marks *itself* a placeholder,
and the 12-key `multi(5,…)` policy taken instead encodes to **13 bytes and one
md1 string** — a keyless BIP-388 template does not pay per key, so it never
forces chunking.

The real one is `mnemonic-toolkit` Examples §5, *"Custom degrading-miniscript
wallet — the pathological example"*: a four-tier vault whose two 32-byte hash
literals and four timelock arguments come to **six descriptor chunks in the recorded walk**. That is the first policy in this work that genuinely
needs a chunk set.

The 5-of-12 document is kept because it is still a real journey and still the
one that exercises NFC. It remains pathological in *operator effort* — 26 plates.

### Corrections already folded in

The pathological document's first draft reported `me bundle`'s refusal as a tool
defect and rendered plates by calling the sidecar directly. That was wrong: the
refusal followed from omitting `--path`, which `md` had warned about at encode
time. The published version supplies `--path`, and its plates and checklist come
from `me bundle --preview`.

## Corrections to the published documents

**The two wallet PDFs state things that later measurement contradicted.** They
are kept as published — a journey is a record of a run — and the corrections
live here, because this is where a reader arrives first. Each is a follow-up in
`design/FOLLOWUPS.md` with the measurement behind it, and each is restated in
the Load Payload document's "Corrections to the two earlier journeys" page.

| # | what the PDFs say or imply | what is true |
| --- | --- | --- |
| F-131 | "Recovery: any 3 of 11 signing keys + md1" | Not a 3-of-11. Four tiers, **eight** distinct minimal key-sets, each with its own timelock, two also needing a hash preimage. False in both directions. |
| F-132 | the engraved set is a complete backup | Tiers 1–2 need the 32-byte preimage `X` to spend. Measured: **0** backup strings carry it, and the checklist now reminds you to back it up separately. |
| F-133 | the tiers degrade weakest-last | INVERTED. Tier 4 (1-of-3) matures at 365.00 d; tier 3 (2-of-2) at ≈455 d — the weakest key-set unlocks ~90 days FIRST. |
| F-134 | the wallet is 26 plates | 26, 38 or 58 depending on an md1-form flag the operator is never shown. The default is the 58 one. |
| F-130 | a restored wallet reproduces the descriptor | Keys byte-identical, addresses unaffected — but restored xpubs lose depth/parent/child, so the descriptor string and its checksum differ. |
| F-136 | `md encode` auto-chunks | It does not; it fails and tells you to retry with `--force-chunked`. Two places say otherwise, including the flag's own help. |
| F-137 | — | Encoder has no depth guard where the decoder does, so an encodable-but-undecodable card may be expressible. **Unconfirmed** — carried on the codec lens's authority. |
| F-139 | `CORPUS.md` §C6 is TBD | This wallet is the answer: six descriptor chunks in this walk. |
| F-140 | `compare-cost`: taproot is +127..+131 vB | True delta **+1..+6 vB**. One side counts its script and the other does not, so it points the wrong way. |

## Findings these runs produced

- **F-126** is resolved. The emulator can gather NFC tags without freezing.
- **F-127 and F-128** were resolved on 2026-08-21. Supply all descriptor
  chunks to `mk encode --from-md1`. Since mk1 version 1 they must be those of the
  policy card that holds every key: a key card names the wallet, not its template.
- **F-129** — `--path` is mandatory for a non-canonical wrapper and flattens
  divergent origins; precedence against the mk1 cards' own origins is unpinned.

From the Load Payload run:

- **F-153** — `me sysw pack`'s refusal named a cause that had not occurred; the
  message is fixed, the 0-based record index is still filed.
- **F-154** — in the original ten-program capture the dots reached x≈322 and
  overlapped the firmware version starting at x≈305. The twelve-program
  capture in the payload journey shows the overlap resolved.
- **F-155** — the home screen is byte-for-byte identical whether a payload is
  loaded, was unloaded, or was never offered.
- **F-156** — the break below.

## These scripts did not run for a while, and nothing said so

`transcript_pathological.sh` and `build_pdf_pathological.py` both read
`inputs/`, which holds the *other* document's twelve cosigners; the pathological
wallet's files were moved to `inputs-pathological/` when the second document was
added and the scripts were never repointed. `build_pdf_pathological.py` also
read its CSS from `design/journey/build_pdf.py` — a directory that has never
existed — and opened a `keys.json` that was never committed.

All four are fixed (2026-08-12, F-156), and the key captions now come from the
committed `inputs-pathological/keys/*.xpub` headers rather than from an
uncommitted artifact. The lesson is the one the documents themselves are about:
**a claim that nothing here is illustrative decays into a promise the moment the
regeneration path stops being exercised.**

## ~~⚠ The shipped PDFs are STALE~~ — RESOLVED 2026-08-21

The warning that stood here said the two wallet PDFs *"embed the retired depth-3
xpubs (`m/84'/0'/N'`) and contain no addresses at all"*, and that a rebuild would
fail because `shots/` has no tracked files.

**Both claims are now false, and were re-measured with `pdftotext` before this
was rewritten:**

| | addresses | retired `84'/0'/N'` | `48'/0'/N'/2'` |
| --- | --- | --- | --- |
| pathological (wsh) | **6** | 0 | 83 |
| operator (5-of-12) | **6** (added 2026-08-21) | 0 | 39 |

The pathological document rebuilds and now carries its addresses — the wallet
became derivable when the depth-4 re-derivation landed, and F-210 fixed the
regeneration path. The operator journey **now shows six** — the address step was added
2026-08-21, and adding it found **F-220**: that journey's engraved card declares
`m` for all twelve slots, so its addresses had to be derived from the cosigner
key *files* rather than recovered from the card. `wsh(...)` is a canonical
wrapper, so nothing ever demanded an origin. The document shows the
`origins: m` block beside its addresses and says so.

`shots/` is still gitignored by design, so a rebuild needs a local capture
first — `python3 capture_pathological.py`. That is a precondition, not a
breakage, and the builder fails loudly (exit 1, published PDF untouched) if the
shots are absent.

**The measurement trap, recorded because it nearly landed in this file:** a
first pass at counting addresses decompressed the PDF's streams and searched
them as latin-1, and reported **0** for a document that has six. PDF text is
font-subset encoded; a naive stream scan is not a text extractor. Use
`pdftotext`. See [[empty-output-is-not-absence]].

## The builds refuse to lie — 2026-08-19

`build_pdf.py`, `build_pdf_pathological.py` and `build_pdf_payload.py` **exit 1
when any referenced screenshot or plate is absent**, listing every one. They
used to render a `missing:` placeholder and exit 0.

The constellation recon measured what that cost: **both wallet journeys were
building with 100 % of their screenshots missing — 19/19 and 13/13 — and both
reported success.** A document that silently asserts less than it claims is the
exact decay this README is otherwise about.

Enforcement is the **default**. `--allow-missing` is an explicit opt-out for a
deliberate draft; it still prints the full list, then exits 0. There is no flag
or environment variable that switches the gate *on* — a gate something has to
enable is a gate that is off whenever someone forgets it.

So the commands below are honest now: if they exit 0, every image in the
document is real.

## The hashlock vault: what to back up

`SeedHammer-II-hashlock-vault-journey.pdf` is a four-tier vault; three tiers
are behind a `sha256` hashlock. Its backup for such a tier is **the preimage
X** (the `ms1` string `ms hashlock` prints), **not the phrase alone**: the
script takes exactly 32 bytes, and a phrase gives them back only with the method
and the hash kind beside it.

```sh
bash derive-hashvault-keys.sh
bash transcript_hashvault.sh > transcript_hashvault.txt
python3 capture_hashvault.py   # also --keyed and --fingerprinted
python3 build_pdf_hashvault.py
python3 spend_hashvault_regtest.py --bitcoin-bin <bitcoind dir>   # spends all four tiers
```

The reasonably complex wallet (`SeedHammer-II-reasonably-complex-wallet-journey.pdf`)
regenerates with `transcript_rcw.sh`, `capture_rcw.py --wrapper tr|wsh --route
keyed|seating`, then `transcript_rcw.sh` again and `build_pdf_rcw.py`.

`prose_gate.py` stops a build whose own sentences state a count, id, address or
exit code that the transcript does not (hashvault, rcw, composer, wallet-policy
and tr-pathological builders). `scripts/test/journey_gates_test.py` checks the
committed files; CI does not run it yet.

## Reproducing

The pathological journey regenerates END TO END — transcript, screenshots and
PDF — with three commands:

```sh
bash transcript_pathological.sh > transcript_pathological.txt 2>&1
python3 capture_pathological.py     # rebuilds emu.wasm, drives it, writes shots/
python3 build_pdf_pathological.py   # writes the PDF
```

`capture_pathological.py` is what F-210 was missing. This README described
`shot_server.py` as the receiver the emulator posts frames to, and **nothing
posted them**: the capture was console code in a session that no longer exists,
so the PDFs were committed while the process behind their screenshots was not.
The driver is now `cmd/emu/shots_pathological.js` in the `seedhammer` fork,
beside the walk drivers, and the runner above drives it in a real browser.

It rebuilds `emu.wasm` first on purpose — a capture against a stale binary
documents the stale binary — and exits non-zero unless all 13 shots arrive
with content, so a partial capture cannot pass for a whole one.

The operator journey rebuilds the same way:

```sh
bash transcript.sh > transcript.txt 2>&1
python3 capture_operator.py         # 18 shots, via cmd/emu/shots_operator.js
python3 build_pdf.py                # writes the PDF
```

Its capture takes about 40 s and **slows the emulator while it cuts**
(`shPace(128)`). At the default walk pace this plate yields so rarely that four
progress samples all landed past 54 % of the cut — bunched at the end, with the
start never seen. A lower pace yields more often and changes nothing about what
is cut; the step total is identical, which is what the driver asserts.

`capture_operator.py --measure` cuts the plate and reports its step total
without capturing anything. That is where the driver's `PLAN_STEPS` comes from,
and how to renew it if the toolpath changes.

All three builders now print their own PDF:

```sh
mkdir -p out shots
bash transcript_payload.sh > out/transcript_payload.txt 2>&1
python3 capture_payload.py                 # rebuilds emu.wasm, drives it, writes shots/p*.png
python3 build_pdf_payload.py               # writes the PDF, via $CHROME
```

`capture_payload.py` drives `shots_payload.js` (kept beside it, not in the fork)
through three fresh-page legs (skip, decline, load). It compares the digest the
device shows with the one the transcript printed, and fails unless the three
home-screen frames the document calls byte-identical (`p04`, `p14`, `p18`) are.

The build scripts expect the artifacts beside them (`out/`, `shots/`), which are
gitignored — the PDFs are the deliverable. `shot_server.py` is the receiver
the emulator page POSTs `canvas.toDataURL()` frames to, which is how the
screenshots are the device framebuffer exactly rather than a cropped browser
window:

```sh
python3 shot_server.py <out-dir> <port> [allowed-origin]   # origin defaults to
                                                           # http://127.0.0.1:8731
```

It accepts frames only from that one origin, and only flat `.png`/`.svg` names
resolving inside `<out-dir>`. Both restrictions matter — see the module docstring
for what the first version of it did instead.

Key derivation for the 5-of-12 document uses `cmd/journeykeys` in the
`seedhammer` fork, which runs the device's own
`bip39.MnemonicSeed → hdkeychain.NewMaster → bip32.Derive → Neuter` path.

## Test material

Every seed in both documents is public by construction — BIP-39's own published
test vectors, or derived deterministically from a published string. **Never put
funds behind them.**
