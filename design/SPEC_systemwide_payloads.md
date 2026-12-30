# SPEC — systemwide payloads: NFC and flash delivery for every program

Status: **IN FORCE** (`me sysw` and the device follow it). Written 2026-08-11 from a brainstorm with the
operator. No code has been written and none may be until this passes the R0
gate at 0 Critical / 0 Important (project rule: risk-set work, and this is
squarely in it — secrets, admission behaviour, eight programs as ruled in 2026-08 and a ninth since 2026-09-02, two repos).

**Amendment S1, 2026-11-22 (DRAFT, pre-R0; no code until it is GREEN).** §14
adds the `mr1` record class (`ClassMr`), the mr1 chunk-set rule, the **kit
door** in Engrave Bundle with its boot routing, and the Refugium build's warning
for a loaded payload that holds a secret. Pointers to it sit in §3.3.1,
§3.3.2, §3.3.3, §8.3 (tests 24 to 32), §11 and §13 (D14). Its three product
questions, STOP-1 to STOP-3 in §14j, are RULED (2026-11-22); nothing in it is open.

**Reference convention:** `EPD§` means a section of `SPEC_encrypted_payload_delivery.md`; a bare `§` means a section of THIS
document. The two specs both have a §2.2, a §5.5 and an §8.1, and an
unqualified number would send a reader to the wrong one.

## 0. What this is, in one paragraph

Today a secret reaches a SeedHammer II program in exactly one way: the operator
types it. The one exception is **Sealed Payload**, which reads an encrypted blob
from flash and can do exactly one thing with what it finds — engrave it. This
spec gives every *other* program two more ways to be fed — **NFC** and a **new
flash region** — and deliberately does **not** give them Sealed Payload's wiping
machinery. Sealed Payload itself does not change.

## 1. The operator's decisions, recorded

These were settled in the 2026-08-11 brainstorm. Each is the operator's call;
several overrule a documented prior decision and are marked where they do.

1. **Sealed Payload is frozen.** It keeps its wipes, idle timer and KDF exactly
   as shipped. Its security failures are acknowledged and will be remedied at a
   future date — see the two follow-ups filed with this spec.
   *Amended 2026-11-22 (Brian, goal 2 kit engraving): a narrow unfreeze. Sealed
   Payload gains format v2 (`SPEC_encrypted_payload_delivery.md` §14: version
   `0x02`, an n-word password form, a titles record) so a Refugium sitting's seed
   plates ride the wiping container; its wipes, idle timer and KDF are unchanged.
   F-124's remedy is now a release gate on that path (EPD §2.2 item 16). Nothing
   in this document's systemwide container changes.*
2. **The other programs abandon that security model.** No secret-residency
   wipes, no idle wipe, no EPD§10.2.4 clock. This does not overrule EPD§2.2 item 12;
   it *extends* it. That item already says "the machine offers two classes of
   program, and only one of them wipes."
3. **Scope is all eight non-Sealed-Payload programs**: Backup Wallet, BIP-39
   Password, Engrave Text, Account Xpub, Engrave Bundle, Engrave Single-Sig,
   Engrave Multisig, BIP-85 Child Seed. (Wallet Policy, shipped after this
   list was ruled, is a NINTH program: its admission row was created
   2026-09-02 by the composer cycle — §3.3.2 — and its seed step is the
   composer spec's own seating, not §3.1's seam. "Eight" elsewhere in this
   document is the 2026-08-11 count.)
4. **The systemwide payload lives in its own flash region**, not the Sealed
   Payload region at `0x10E00000`.
5. **Two container variants**: sealed (passphrase + KDF) and plaintext
   (operator-compared hash). The sealed variant unlocks **once per session**.
6. **The plaintext variant may carry secret record classes**, flagged on screen
   at load, paired with an operator-initiated erase.
7. **Verification depth is the operator's choice**, with the full menu, and the
   detection probabilities live in the documentation rather than on the panel.
8. **`me` offers three passphrase modes** — none, user-supplied ASCII, and
   generated N BIP-39 words (`2 ≤ N ≤ 24`, default 12). Not `[cliff]`-above over
   secret content requires an explicit command-line flag.

   **This decision was made, reversed, and remade, and the round trip is worth
   keeping.** R0-C4 found that a user-supplied passphrase had no device entry
   path, so the mode was dropped. The operator then observed that the blocker is
   *which keyboard the unlock flow happens to use*, not a missing capability —
   `NewPassphraseKeyboard` (`gui/passphrase_keyboard.go:76`) is free-text and
   already exists. So the mode is restored, behind a **keyboard choice**.

   **This overrules a normative MUST NOT, and §1's preamble requires that be
   marked (R2-I4).** EPD§2.2 item 1 and EPD§8 forbid a user-supplied
   passphrase, and `crates/me-cli/src/seal/passphrase.rs`'s module doc gives the
   reason: "GENERATED, never user-supplied… a human-chosen passphrase is worth
   25–35 bits — one rented GPU, minutes. `age` reached the same conclusion." The
   operator overrules it deliberately, with §6.1's numbers in view, and §6.2.1
   prices the mode at **0 bits** so nothing downstream mistakes it for
   protection. An earlier fold deleted this acknowledgement; it is restored
   because §1 promises overruled decisions are marked where they occur.

   **NARROWED 2026-08-12 (operator ruling; §13 D4) — the round trip gained a
   fourth leg.** The restored mode survives, but every token of a user-supplied
   passphrase must now be a BIP-39 English word, checked after normalisation
   (which lowercases). The keyboard-choice premise below did not hold in
   practice: the device only ever grew the word keyboard, so an ASCII
   passphrase sealed a payload the machine it was for could never open.
   Offered cheap-and-narrowing (`me` refuses at `pack`, naming the offending
   token) against expensive-and-complete (build §8a's free-text keyboard), the
   operator chose to narrow the host. What did NOT change: two words are still
   legal, still below `[cliff]`, and still only warn.

8a. **The operator picks the keyboard at unlock: BIP-39 word, or free-text
    ASCII.** *(SUPERSEDED 2026-08-12 — §13 D4. With every packable passphrase
    made of wordlist tokens, the word keyboard is the only unlock surface the
    device needs, and the free-text keyboard — never built — is no longer
    required. The byte-identical-KDF-input rule below still binds; it is now
    discharged trivially, because exactly one keyboard exists. The text stands,
    as §1 keeps its round trips.)* The word keyboard is the default landing, since the generated mode
    is the common case and twelve words are far easier to type with wordlist
    completion. Both normalise through the **same rule** — EPD§8.1's lowercase,
    single-space form — so a word passphrase entered on either keyboard produces
    **byte-identical KDF input**, which is why no header field declares the
    type. (The *rule* is shared; the `seal.NormalisePassphrase` **function** is
    not the required carrier, and R3-I4 is why that distinction is drawn: its
    signature takes and returns a Go `string`, which is exactly the allocation
    §6.2.2's caller-owned buffer and test 21 exist to avoid. Normalise into the
    buffer.) A declared type
    would be an attacker-flippable byte whose only effect is presenting the
    wrong keyboard.

8b. **The checksum gate is PER-INVOCATION, not a property of the keyboard.**
    Operator ruling 2026-08-11, and the root fix for R1-C2. Seed entry keeps the
    gate; **passphrase entry drops it at every length, 2 through 24.** A
    passphrase that happens to satisfy the BIP-39 checksum is fine and nothing
    requires it.

8c. **Variable-length word entry terminates on a `done` key, and the count is
    confirmed before the KDF.** Operator ruling 2026-08-11.

    Seed entry never needed a terminator because N was known; passphrase entry
    has no natural end.

    **`done` is a SCREEN-LEVEL BUTTON, not a keyboard key** — corrected by R0
    round 5 (B), which found the earlier wording unbuildable two ways at once.
    The word path builds `NewKeyboard` (`gui/gui.go:728`), **not**
    `PassphraseKeyboard`, so an opt-in on the latter would appear on the
    free-text path and never on the one needing a terminator. And `NewKeyboard`
    has no opt-in parameter at all, while its `rune()` would feed a `done` rune
    into `Fragment` and **panic in `bip39.ClosestWord`**.

    So the terminator lives where the existing nav affordances live — beside the
    back arrow and the checkmark, outside the key grid. That needs no keyboard
    change, cannot reach `Fragment`, and appears only on the screen that draws
    it. The free-text path needs no terminator: it has no word count to end.

    **The confirmation is the safety, not the key.** Both a misplaced `done`
    press and an accept-on-empty-field would silently truncate the passphrase,
    and the operator would then wait ~31 s for a KDF whose failure is
    indistinguishable from having typed the wrong words. A `N words — unlock?`
    screen makes the truncation visible before it costs anything. Variable
    length introduces a second way to be wrong that looks exactly like the
    first, and this is what separates them.

    Without this the feature is broken at its default: `gui/gui.go:817`'s
    `refreshCands` masks the keyboard to `bip39.LastWordCandidates` the moment
    the cursor reaches the final slot — `gui/unlock_kdf.go:350` calls it "the
    checksum gate" — so **15 of every 16 uniformly generated 12-word passphrases
    would be permanently unopenable** (128 valid last words of 2048). Any N
    divisible by 3 is affected.
9. **Verification is never forced.** The operator may bypass it, or assert a
   by-eye check the device cannot confirm. **Added 2026-08-11 (R0-C3).**

## 2. What already exists, and what genuinely has to be built

The single most important finding of the brainstorm is how much of this is
already specified. Building the wrong thing here would mean re-inventing
controls that exist and are vectored.

### 2.1 Already exists — do not rebuild

| Thing | Where | Note |
| --- | --- | --- |
| An **unsealed** container variant | `seal/wire.go:95`, `Header.Sealed()` | `ct_len == 0` means no encryption, no tag |
| The **operator-compared hash** for that case | EPD§6.6, NORMATIVE | "an out-of-band check the attacker does not control" |
| A **legible display format** for it | EPD§6.6 | first 16 bytes, 8 groups of 4: `a26e d22b b747 dfd0 2367 06ad 14c1 9679` |
| **Downgrade detection** | EPD§6.6's `sealed` byte | stripping a sealed payload to plaintext changes the digest; vectors D and E pin it |
| **Record classification** | `seal/record.go` | `ClassMnemonic`, `ClassCodex32Secret`, `ClassDescriptor`, `ClassMDMK`, `ClassAddress` |
| The **secrecy predicate** | `seal/session.go:17` | `ClassCodex32Secret \|\| ClassMnemonic` |
| **Passphrase generation from a CSPRNG** | `crates/me-cli/src/seal/passphrase.rs` | 12 words / 128 bits, `rand::rng()`, `Zeroizing` |
| **Secrets arriving over NFC** | `gui/scan.go` | already parses `bip39.Parse` and `codex32.New` off a tag |

That last row deserves emphasis because the project's own documents imply
otherwise. **"`ms1` never travels over NFC" was never a property of the
scanner.** The scanner has always accepted it; the rule was enforced by which
flows consume `act.scan`, and `engraveObjectFlow` already has
`case codex32.String`. This spec makes the existing capability deliberate and
routed, rather than latent and undocumented.

### 2.2 Genuinely new

1. A **second flash region** and its container magic (§4).
2. **Widened admission** — a record class for free text, and secret classes
   permitted outside an encrypted section (§5). **Normative → Rust first.**
3. **Routing**: records reaching programs other than the engraver (§3).
4. A **session** that survives across programs until power-off (§3.2).
5. The **verification-depth menu** (§7).
6. **`me` passphrase modes** and `[cliff]` flag (§6).
7. An **NFC source for the emulator**, so the new path is testable (§8.2).
8. **A NEW device unlock flow, and a change to a SHARED one.** R2-I1 asked for
   this and R3-I3 corrected it: forbidding one function is not enough, because
   the two obstacles live in two different places.

   | obstacle | where | what it does |
   | --- | --- | --- |
   | `!m.Valid()` | `gui/unlock_kdf.go:168`, `:359` | rejects every `len(m) % 3 != 0` outright |
   | `refreshCands` → `bip39.LastWordCandidates` | `gui/gui.go:817`, inside `inputWordsFlow` | masks the final slot to checksum-valid words |
   | **fixed length** | `inputWordsFlow` fills a PRE-SIZED slice | N must be known before entry, so there is nowhere for §8c's `done` to land |
   | **no terminator** | `gui/gui.go:727` | no key ends entry early |
   | **no return value** | `gui/gui.go:792` | the flow cannot report how many words were actually entered |

   R4-I2 added the last three: the first table named the two obstacles a
   reviewer had pointed at and stopped there, which is the same
   fixed-what-was-named habit this spec keeps being caught by. All five must be
   addressed or arbitrary-N entry does not work.

   So: the systemwide unlock **may not reuse `unlockPassphraseFlow`** (the
   first row), **and `inputWordsFlow` must gain a per-invocation switch for the
   second** — it is shared with five call sites that all still want the mask,
   so it cannot simply be removed. §8b's per-invocation ruling is about
   `refreshCands`, not about `unlockPassphraseFlow`, and naming only the latter
   left the actual blocker in place.
9. **A `done` affordance for word entry** (§8c) — a screen-level button beside
   the existing nav controls, **not** a keyboard key. §8c gives the reason the
   keyboard route is unbuildable: `NewKeyboard` has no opt-in parameter, and a
   `done` rune would panic in `bip39.ClosestWord`.

## 3. Architecture

### 3.1 One shared seam, plus four individual wirings

**MEASURED, after R0-I4 caught the first draft asserting a count its own list
contradicted.** `seedEntryFlow` (`gui/derive_xpub.go:88`) has **7 call sites
across 4 programs**:

| program | sites |
| --- | --- |
| BIP-85 Child Seed | `bip85.go:271` |
| Account Xpub | `derive_xpub.go:107` |
| Engrave Single-Sig | `singlesig.go:33`, `singlesig_verify.go:67` |
| Engrave Multisig | `multisig.go:91`, `multisig_build.go:58`, `multisig_verify.go:50` |

**Two of those 7 sites are verify re-entries, and they are the reason the seam
cannot simply be widened in place (R0-C1).** `seedEntryFlow` is the FIRST
statement of both `singleSigVerifyFlow` and `multisigVerifyFlow`, so a widened
seam offers "Payload" at the verify prompt — and §7.4 forbids exactly that.
A rule stated only in prose is not a mechanism.

**NORMATIVE: there are two entry points, not one flag.**

```
seedEntryFlow(ctx, th)            offers Typed / Scanned / Payload
seedEntryFlowTypedOnly(ctx, th)   offers Typed. No parameter, no source menu.
```

The verify re-entries call the second. A boolean parameter on one function was
rejected deliberately: a boolean can be passed wrongly and the wrong value still
compiles, whereas a verify flow that has no way to name the payload source
cannot reach it by any argument. The test is then structural — no verify flow
mentions `seedEntryFlow` — rather than behavioural, which is what R0-C1 showed
test 1 could not achieve at the store layer alone.

**"One seam, not eight" is therefore false as originally written, and the spec
says so rather than keeping the slogan.** The seam covers 4 of the 8 programs
ruled in decision 3 (Wallet Policy, the ninth, added 2026-09-02, takes a seed
through the composer spec's §7d seating — mnemonic-engrave
`SPEC_wallet_policy_composer.md` — not through this seam; it is neither of the
two groups below). The other four do not share a helper at all: `backupWallet` uses `newInputFlow`
(exactly one non-test caller, `gui.go:1704`), and BIP-39 Password, Engrave Text
and Engrave Bundle each have their own entry path.

So the work is **one shared seam plus four individual wirings**, and each of the
four gets its own admission test rather than inheriting one. Pretending
otherwise would have under-scoped the implementation by half the programs.

### 3.2 The session

Unlocking the sealed variant runs the KDF **once**; the decrypted records live
in a session store until power-off. No idle timer, no automatic wipe — per
decision 2.

The store holds **classified records, not a blob**, so a program asks for "a
mnemonic" and cannot be handed a descriptor by accident.

**The screen where a record ENTERS a program names its source** — `from
payload`, `from tag`, `typed`. Provenance must never be something established
by reading code. *(SCOPED 2026-08-12, §13 D5. This sentence read "every screen
that consumes a record" until the journeys review measured what that costs: no
provenance survives `take()` — `gui/sysw_session.go:71` returns a bare record —
so naming the source on every downstream screen means reshaping the session to
carry provenance through the whole engrave pipeline, the same reshaping the
operator declined for §5.5's reminder and for the same reason. The
point-of-entry screen needs no reshaping: the flow that accepted the offer
knows what it accepted.)*

The Sealed Payload program has its **own** session semantics and does not share
this store. Two features, two regions, no shared state.

#### 3.2.1 The store — NORMATIVE

```
identity   [32]byte      the §5.4.1 identity digest. NOT the EPD§6.6
                         public-data digest, which does not exist when
                         pub_len == 0 (R1-C3)
compared   bool          set per `[compared]` (§12.2). NOT "the operator
                         compared the digest" -- that is only one of the two
                         routes, and glossing it as the whole rule inside a
                         NORMATIVE block is how R4-I3 found a second definition
                         the gate could not see
sealed     bool          which container variant it came from
weak       bool          sealed, and its passphrase is NOT `[cliff]`-above
                         (§12.1). Named `weak` for brevity only: `[cliff]` is a
                         word count, so `weak == false` does not mean strong
records    []{class, body}   classified at load, never re-sniffed at use
```

One entry, not a list: **the store holds at most one payload.** Loading a second
replaces the first outright. A list would raise "which payload did this record
come from" at every consumption, and that question has exactly one safe answer
when there is only ever one.

**Lifetime is the process.** The store is cleared when the firmware restarts and
at no other time — there is no timer and no idle wipe (decision 2). "Until
power-off" means precisely that: the machine losing power, or `Init()` rebooting
it. No flow clears the store on exit, because a flow that cleared it would
silently reintroduce the per-program KDF that "once per session" exists to
avoid.

**`records` are classified once, at load.** Re-sniffing at the point of use
would let one byte string be admitted as one class and consumed as another.

### 3.3 Admission is one function — the table is NORMATIVE

Today this logic is spread across `engraveObjectFlow`'s type switch and each
flow's private assumptions. Consolidating it is what makes the rest of this
reviewable, and the table below is the consolidation. **An implementer
transcribes it; nothing here is left to be derived.**

**First, a simplification that took a wrong turn to find.** The obvious shape is
a three-axis matrix — `(class, container, program)`. It is the wrong shape. The
container variant does **not** gate admission: decision 6 says the plaintext
variant may carry any class the sealed one may. What the container changes is
whether a **flag** is raised. So:

> **Admission is `(class → program)`. The container variant selects flags, never
> admission.** Two rules, each testable alone, instead of one matrix with a
> redundant axis.

#### 3.3.1 Record classes

| class | secret? | source |
| --- | --- | --- |
| `ClassMnemonic` | **yes** | exists, `seal/record.go` |
| `ClassCodex32Secret` | **yes** | exists |
| `ClassPassphrase` | **yes** | **NEW** (§5.3) |
| `ClassFreeText` | no | **NEW** (§5.3) |
| `ClassDescriptor` | no | exists |
| `ClassMDMK` | no | exists |
| `ClassAddress` | no | exists |
| `ClassKey` | no | **NEW** (§5.3; composer spec §6a): `key:<hex of "[fingerprint/path]xpub">`, a cosigner key for seating |
| `ClassHash` | no | **NEW** (§5.3; composer spec §6a): `hash:<64 lowercase hex>`, a 32-byte sha256 digest for a hashlock |
| `ClassNow` | no | **NEW** (§5.3; composer spec §6a): `now:<hex of "<seconds>[,<height>]">`, the pack time |
| `ClassMr` | no | **NEW 2026-11-22** (§14b): one `mr1` string, a single-string card or one chunk of a card, lowercase |

**The three composer classes are NOT secret** (added 2026-09-02, composer Stage
1): a cosigner's extended public key, a digest and a timestamp are public by
construction. `ClassNow` is a LOWER BOUND on the present — the pack time — that
the device, which has no clock, echoes beside a time lock — and uses for its
lock-entry refusals (a date below the bound, the 2009 floor: composer §6b) —
and never encodes into anything (mnemonic-engrave
`SPEC_wallet_policy_composer.md` §6a, C24). Their
per-class body rules and refusal lines live in that spec (§6a, §8n); this
document records only the classes, their admission and their prefixes.

The secret column **extends `seal/session.go:17`**, which today reads
`ClassCodex32Secret || ClassMnemonic`. It becomes those two plus
`ClassPassphrase`. **`ClassFreeText` is NOT secret** even though an operator may
put anything in it — the class states what the format guarantees, not what a
human might do, and a class that claimed secrecy it cannot enforce would be the
same over-claim F-123 was filed against.

#### 3.3.2 The admission table — NORMATIVE

`•` = admitted. Blank = refused with a named reason.

| program | Mnem | Cdx32 | Passph | FreeText | Descr | MDMK | Addr | Key | Hash | Now | Mr |
| --- | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| Backup Wallet | • | • | | | | | | | | | |
| BIP-39 Password | | | • | | | | | | | | |
| Engrave Text | | | | • | | | | | | | |
| Account Xpub | • | • | • | | | | | | | | |
| Engrave Bundle | | | | | • | • | | | | | • |
| Engrave Single-Sig | • | • | • | | | • | | | | | |
| Engrave Multisig | • | • | • | | • | • | | | | | |
| Wallet Policy | • | • | • | | • | • | | • | • | • | |
| BIP-85 Child Seed | • | • | • | | | | | | | | |
| *Sealed Payload* | — | — | — | — | — | — | — | — | — | — | — |

Rows that need their reason recorded, because a reviewer will otherwise have to
reconstruct it:

- **`ClassPassphrase` is admitted wherever a seed is**, because those programs
  already take an optional BIP-39 passphrase alongside the mnemonic
  (`deriveAccountXpub(m, passphrase, …)` at `gui/derive.go:19`,
  `deriveBip85Child` at `gui/bip85.go:61`, `deriveMultisigLeg` at
  `gui/multisig_derive.go:32`). Admitting it is matching an existing parameter,
  not inventing a capability.
- **Backup Wallet refuses `ClassPassphrase`** because it engraves the mnemonic
  itself, and the passphrase is deliberately never engraved and never in the QR
  — the words and the SeedQR are byte-identical with or without one. A
  passphrase reaching it would have nowhere to go.
- **`ClassMDMK` is admitted to the two multisig-capable programs** for the
  supplied-md1 path they already have (`deriveMultisigLeg`'s `suppliedMd1`).
- **`ClassAddress` is admitted nowhere.** It is consumed only by the
  verify-address flow, which `engraveObjectFlow` deliberately has no case for
  (R0-M5). This spec does not change that.
- **Wallet Policy (row CREATED 2026-09-02, composer Stage 1; F-415 named the
  gap).** The fork has carried a `progWalletPolicy` admission map since 2026-08-20
  (`gui/sysw_admit.go` at `09c5f14`: `ClassDescriptor`, `ClassMDMK`; S2 added
  the Descriptor cell's first consumer on 2026-08-29) with no row here. The
  row now records the COMPOSER's admission (mnemonic-engrave
  `SPEC_wallet_policy_composer.md` C12, §6a, §10 item 6): the three seed
  classes, so the device can fill slots from a seed exactly as Multisig Build
  does — this reverses `gui/sysw_admit.go`'s "NO seed class … least privilege"
  comment, which the composer spec rewrites — plus `Descriptor` and `MDMK` (the
  existing consume path) and the three composer classes, which no other
  program admits. `FreeText` and `Address` are refused. Because a seed becomes
  admitted at Wallet Policy for the first time, §3.3.3's F1 and F2 fire inside
  the composer's seed step exactly as they do in Multisig Build.
- **`progTransaction` has an admission map in the fork and NO row here, and
  §3.3.1 has no `ClassMt`/`ClassTx` rows** (`sysw/record.go` carries both, not
  secret). Noted 2026-09-02 while creating the Wallet Policy row; F-415's
  remaining half. Filed as mnemonic-engrave F-450 with the payload spec's next
  cycle as owner; not created by this fold.
- **`ClassMr` is admitted at Engrave Bundle alone (column added 2026-11-22,
  §14d)**, and only through the kit door: an mr1 record is engraved as part
  of a whole kit or not at all, never gathered as a loose card. The column is
  added without the `Mt`/`Tx` columns F-450 still owes; that gap is unchanged.
- **Sealed Payload is dashes, not blanks** — it is out of scope entirely
  (decision 1), not a program whose every cell happens to be refused.

**RULED AT FOLD, 2026-08-12 — the table is the normative RECORD; enforcement is
per-site and structural (§13 D7).** The journeys review measured the
implementation AS OF 2026-08-12: the table was transcribed cell-perfectly into
`gui/sysw_admit.go`, and its `admits()` had **zero non-test callers** — every
consumption site instead names exactly one class in its `take`/`syswOffer`
call, and each named class is a `•` in its program's row (checked cell by
cell). Two dated departures since, both recorded rather than papered over: the
Wallet Policy row and the `Key`/`Hash`/`Now` columns created 2026-09-02 are NOT
yet transcribed (the fork's `progWalletPolicy` map carries `ClassDescriptor`
and `ClassMDMK` only, and `sysw.Class` has no composer members yet) — the
composer's device stages transcribe them; and the Engrave Transaction cycle
(2026-08-25) gave `admits()` one production caller,
`gui/sysw_unload.go:89` (`syswPayloadHasTransaction`), so "zero" is the
2026-08-12 measurement. That is not the drift it looks like; it is the better mechanism, by this
spec's own §3.1 argument. A run-time `admits()` call at those sites could never
return false — each site's class is hard-coded and admitted — so wiring it in
would add a check that cannot fail, while a wrong future site could simply omit
the call. A call site that has no way to name a refused class cannot reach it
by any argument. So:

- **The table stays NORMATIVE — as the oracle, not as a function.** A call site
  naming a class outside its program's row is a defect, and a structural test
  reconciles every consumption call site against the table (plan stage 13),
  exactly as test 16 already does for the verify seam. `admits()` remains as
  the table's transcription and becomes that test's oracle.
- **"Refused with a named reason" manifests as ABSENCE**: a program never
  offers a class its row refuses, and the reason lives in this section's
  notes. No run-time refusal screen exists, because no run-time path can ask.
- **Reachability, recorded 2026-08-12 so nobody reconstructs it from code:**
  an admitted cell is a PERMISSION, not a promise that every screen offers it.
  Cells with no consumption path today: `ClassCodex32Secret` everywhere (the
  inconsistency below); `ClassPassphrase` at the four seam programs (their
  optional-passphrase step, `passphraseFlow` at `gui/gui.go:654`, never offers
  the payload); `ClassMDMK` at Single-Sig and Multisig (the supplied-md1
  path). Plan stage 13 serves the cells that already have carriers; the plan's
  journey map names the rest as open. Added 2026-09-02 with the Wallet Policy
  row: six of its eight admitted cells have no consumption path today (`Mnem`,
  `Cdx32`, `Passph`, `Key`, `Hash`, `Now`; only `Descr` and `MDMK` are
  consumed, `gui/sysw_admit_oracle_test.go`), and `Cdx32` there is a FIFTH
  unservable-until-carried cell that the composer actively requires (its §7d:
  "seeds — BIP-39 words or ms1"). The composer's device stages are their
  carriers.
- **A spec-internal inconsistency, found by the review and recorded rather than
  papered over:** §3.1's NORMATIVE seam signature returns `bip39.Mnemonic`,
  which cannot carry the `ClassCodex32Secret` this table admits to all four
  seam programs. The cells stand — a codex32 secret IS seed material, and
  Backup Wallet's typed menu already accepts M*1 strings — but they are
  unservable until the seam gains a carrier type. That is a design change with
  its own trade-offs, deliberately not smuggled into a fold; the plan records
  it as open.

#### 3.3.2a NFC records are admitted by the SAME TABLE — NORMATIVE (R0-I6; mechanism revised 2026-08-12)

**"Source is not an admission input" is about the TABLE, not about §5.4.1's
`[compared]` precondition (R1-M1).** The class table is source-blind. The
`[compared]` gate is a separate, earlier check on the *payload* — it asks whether
this payload was authenticated at all, before any record of it is classified.
An NFC record has no payload and no `[compared]` gate; it is admitted by class and
flagged by F4.

**The order is NORMATIVE, and §5.4.1 governs (R2-M1): `[compared]` is checked at
CONSUMPTION**, not before classification. Classification happens once at load
(§3.2.1) and is independent of authentication; what `[compared]` gates is whether
a classified record may be *handed to a program*. "Before any record of it is
classified" was loose wording here and is withdrawn.

The table's axis is `(class → program)` and says nothing about where a record
came from, which left the NFC path — the one §5.4 just removed all integrity
checking from — outside the single admission function.

**It is not outside it.** An NFC-delivered record is admitted by the same table,
by class, exactly as a payload-delivered one. Source is not an admission input;
it is a **flag** input (F3, and F4 below). One TABLE, every path, no
exceptions — which was the point of §3.3 and which the first draft's tuple
quietly broke. *(Revised 2026-08-12, §13 D7: this rule was first written as
"one FUNCTION, every path". The rule survives — admission is class-only and
source-blind — but its mechanism is per-site and structural; §3.3.2's ruling
says why.)*

#### 3.3.3 The flag rules — NORMATIVE

Evaluated after admission, never as part of it. Each is independent; more than
one can fire.

| # | condition | screen says |
| --- | --- | --- |
| F1 | admitted class is secret **and** container is plaintext | this secret is unencrypted in flash; offers erase (§5.5) |
| F2 | admitted class is secret **and** the store's `weak` (§3.2.1: sealed, and its passphrase not `[cliff]`-above) | this secret is weakly protected |
| F3 | always, for anything not typed | the source, at the screen where the record enters the program (§3.2, as scoped 2026-08-12) |
| F4 | admitted class is secret **and** source is NFC | this secret arrived with **no integrity check at all** — §5.4 scopes digest verification to flash, so nothing stands behind a tag's contents |

Two amendments, 2026-08-12: **F2's condition row omitted `sealed`** — read
literally it fired on plaintext payloads too, double-flagging beside F1; the
implementation carries the `sealed` conjunct and §3.2.1's `weak` was always the
intended condition, so the row now cites it (the code was right, the row was
stale). And **secrecy in F1, F2 and F4 reads through `[mdmk-decode]` (§12.6)**:
an unconfirmed `ClassMDMK` record counts as secret — added with the §13 D6
demotion.

A third amendment, 2026-11-22 (§14f): **in the Refugium build, a loaded payload (plaintext or sealed) holding a genuinely secret class
gets one more warning line**, which names the Sealed
Payload as the only way secrets travel in that build. It warns and does not
refuse (Brian's Q3 ruling). `ClassMr` is not secret and raises no flag but F3.

## 4. The flash region

**DECIDED 2026-08-11 (operator): `0x10D00000`–`0x10D10000`**, 64 KiB,
16 × 4 KiB sectors. Fixed and normative, for the same reason `PayloadAddr` is:
any other value produces a blob the device never looks at.

Measured constraints, from EPD§3 and EPD§5:

| Fact | Value |
| --- | --- |
| Flash | 16 MB, `0x10000000`–`0x11000000` |
| Firmware image ends | `0x10135300` |
| Sector `picotool load` touches | `0x10136000` |
| Sealed Payload region | `0x10E00000`–`0x10E10000` |
| Must stay clear | top sector `0x10FFF000` (`--abs-block` defaults to `0x10ffff00`) |
| Hard limit | past `0x11000000` a write wraps to `0x10000000` and destroys the firmware (RP2350 datasheet section 5.5.2) |

`0x10D00000` sits a full megabyte below the Sealed Payload region. **The
separation is the point**: adjacent regions mean a length bug in either runs
into the other's data, while a megabyte of unprogrammed flash between them keeps
an overrun local. ~12.8 MB is unallocated, so the clearance costs nothing.

### 4.1 The magic — NORMATIVE

**8 bytes, ASCII, `MNEMSYSW`.** Eight to match `MNEMBLOB` (`seal/wire.go:25`) so
both containers present a same-width discriminator at offset 0, and `SYSW` for
*systemwide*. A reader that finds `MNEMBLOB` at `0x10D00000`, or `MNEMSYSW` at
`0x10E00000`, **refuses** — it does not attempt to parse a container it
recognises at the wrong address. See §8.3 test 7.

**A distinct container magic**, not `MNEMBLOB`. Rationale: the operator froze
Sealed Payload, and widening the format it depends on would unfreeze it through
the back door. A distinct magic also means a blob written to the wrong address
is *rejected* rather than half-understood.

## 5. The container

The header is EPD§6's with another magic. All integers are big-endian.

| Offset | Size | Field | Sealed (`ct_len` > 0) | Plain (`ct_len` = 0) |
| --- | --- | --- | --- | --- |
| 0 | 8 | `magic` | ASCII `MNEMSYSW` | the same |
| 8 | 1 | `version` | `0x01` | `0x01` |
| 9 | 1 | `kdf` | `0x01` = PBKDF2-HMAC-SHA256 | `0x00` |
| 10 | 1 | `aead` | `0x01` = AES-256-GCM | `0x00` |
| 11 | 1 | `reserved` | `0x00` | `0x00` |
| 12 | 4 | `iterations` | 100,000 to 2,000,000 | 0 |
| 16 | 16 | `salt` | fresh for each container | all zero |
| 32 | 12 | `iv` | fresh for each container | all zero |
| 44 | 4 | `pub_len` | length of the public section | the same |
| 48 | 4 | `ct_len` | length of the ciphertext, without the tag | 0 |
| 52 | `pub_len` | public records | in the clear, joined by one LF | the same |
| 52 + `pub_len` | `ct_len` | ciphertext | the secret records, joined by one LF | none |
| then | 16 | tag | AES-256-GCM | none |

`pub_len` and `ct_len` are at most 32,734 bytes each (`(65,536 - 52 - 16) / 2`), so
two full sections fit the region. The key, 32 bytes, is PBKDF2 of the normalised
passphrase (§12.5) with the salt; the additional data is the header and the public
section (§5.4). Two digests are taken over a container: the one that is shown,
`SHA-256("MNEMSYSW/pub/v1" ‖ 0x00 ‖ sealed ‖ number of public records, modulo 256 ‖
public section)`, its first 16 bytes (EPD§6.6, §12.4), and the identity of §12.3, whose
label is `MNEMSYSW/id/v1`.

**What follows the container.** The region is 64 KiB and a container is as long as its
header says. In flash a reader ignores every byte after it: they are `0xFF`, or the
rest of an older, longer payload, because `picotool load` rewrites only the sectors
of the new one. That rest can be a seed in clear. In a file those bytes are foreign, and
`me sysw show` says how many there are; `0xFF` alone is the padding of `--region`.
So `me sysw pack` prints, with the load command, the command that erases the region
first; an image made with `--region` covers it whole and needs none.

**Why 100,000 iterations here and 300,000 in `MNEMBLOB`.** Both defaults are for a
generated passphrase of 12 words, about 128 bits, which no number of iterations is needed to
protect. The iterations are a reserve for a weaker one. A systemwide payload is opened
again at each session, and the person waits about 13 seconds for 100,000; a Sealed
Payload is opened once to cut a wallet's plates, and may cost 40 seconds. (Measured by
stopwatch: 40.2 s for 300,000, `HARDWARE_RESULT_2026-08-09_phaseB2b.md` §8.1a; the 13 s
are a third of it. The 30.9 s of EPD§7.1 are the derivation alone.)
A payload with a short passphrase should be made with `--iterations` higher.

Reuses EPD§6.6's hash construction and `seal/record.go`'s classification. Its own
admission rules.

### 5.1 Sealed variant

Passphrase + PBKDF2-SHA256 + AES-256-GCM, as `MNEMBLOB`. Unlocked once per
session (§3.2).

### 5.2 Plaintext variant

No encryption, therefore no key, therefore no tag, therefore **no
authentication**. What stands in its place is EPD§6.6's hash: `me` prints it at
creation, the device displays it at load, and **the operator compares**.

**The device never detects a hash mismatch.** It has no idea what the operator
wrote down. The machine's own failures are structural only — wrong magic, bad
lengths, records that do not decode — and they get **named reasons, never the
words "payload unreadable"**, because EPD§2.2 item 4 trains operators to read that
exact phrase as *tampering*. A wrong file in the region is not an attack and
must not be reported as one.

**The fields that only a sealed container uses are zero (ruled 2026-12-25).** When
`ct_len` is 0, bytes 9 to 43 of the header (kdf, aead, reserved, iterations, salt,
iv) MUST all be zero, and a reader refuses anything else, as EPD§6.2 does for
`MNEMBLOB`. So one payload has one container and one identity (§12.3). The host and
the device say "payload: `<field>` must be zero when nothing is encrypted"; a set
byte 11 keeps its own sentence. Vectors: `testdata/sysw_header_vectors.json`, one row
for each byte.

### 5.3 Widened admission — NORMATIVE, Rust first

Today the public section admits **`ClassMDMK` only** (`seal/record.go`'s own
fail-closed comment says so). Two changes ruled 2026-08-11, and a third added
2026-09-02:

1. **A record class for free text**, so Engrave Text can be fed. None exists.
2. **Secret classes permitted in a plaintext container.** An unsealed payload
   has no encrypted section, so a secret has nowhere else to live.
3. **Three composer record classes** (`ClassKey`, `ClassHash`, `ClassNow`;
   §3.3.1) so the Wallet Policy composer can be fed cosigner keys, hashlock
   digests and the pack time.

All three are wire/admission behaviour. Per the Rust-primary rule they land in
`mnemonic-engrave`'s Rust **with test vectors first** (the composer classes:
`me sysw pack`, composer spec §10 item 2, with the cross-language fixture of its
§12 item 8); the fork's Go is a behaviour-faithful port and may never lead.

#### 5.3.1 The two new classes collide with EPD§6.4 — and are ENCODED, not exempted (the three composer classes inherit the encoding, see the end of this section)

Writing this section specifically is what found the collision, and it is a hard
one. EPD§6.4 is normative and emphatic:

> "Every record MUST be the canonical, unbroken string — **no interior spaces,
> no hyphens, no grouping of any kind**."

and it justifies LF as the separator on the grounds that "no constellation
string contains a newline."

**Both new classes violate both clauses.** `Hello, World!` has spaces.
`correct horse battery staple` has spaces. And Engrave Text's keyboard carries
an **`nl` key**, so free text can contain the exact byte used as the record
separator. EPD§6.6 additionally hashes "canonical **LOWERCASE** records", so any
encoding must also survive lowercasing.

**The exemption is refused.** (The three composer classes of 2026-09-02 carry
no interior space, hyphen or LF in their bodies, so they do not collide with
EPD§6.4 at all; they take the hex encoding anyway, for the lowercasing and
on-screen-comparison reasons below and so that one rule covers every prefixed
record.) Relaxing EPD§6.4 for two classes would weaken the
rule for all of them, and that rule is load-bearing for a reason EPD states at
length: `mdmkFlow`/`bundleEngrave` engrave records **verbatim**, so a record
carrying separator characters the BCH checksum never covered turns a scratch on
the operator's only copy into silently-absorbed damage rather than a detected
error.

**So the body is encoded, and the record stays canonical:**

```
text:<lowercase hex of the UTF-8 bytes>
pass:<lowercase hex of the UTF-8 bytes>
key:<lowercase hex of the UTF-8 bytes of "[fingerprint/path]xpub">   (composer, 2026-09-02)
hash:<64 lowercase hex: the 32-byte digest itself>                    (composer, 2026-09-02)
now:<lowercase hex of the UTF-8 bytes of "<seconds>[,<height>]">      (composer, 2026-09-02)
```

The three composer prefixes follow the same rule as the first two (reserved,
lowercase hex body, matched before the sniffers, a body that fails ANY rule is
`ClassUnknown` and refused); their per-class body rules and the operator-facing
lines are normative in mnemonic-engrave `SPEC_wallet_policy_composer.md` §6a and
§8n, and `tx:` (the transaction cycle's prefix) is governed by that cycle's spec.

**The digest label is `"MNEMSYSW/pub/v1"`, not `"MNEMBLOB/pub/v1"` (R0-M1).**
EPD§6.6's label exists to stop cross-context collisions, and §4 insists the two
containers be distinguishable; reusing the label would have made two containers
the spec separates produce identical digests over identical public sections.
The construction is otherwise EPD§6.6's, verbatim.

Lowercase hex, not base64 or base32: it is case-insensitive by construction so
lowercasing cannot destroy it, it contains no space, hyphen or LF, and it is the
easiest form for a human to compare on a screen. The cost is 2×, against
`MaxSectionLen` of 32,734 — about 16 KB of text, far past what 24 engraved lines
can hold, so the expansion binds nothing real. (The cap was 8191 until the
transaction-engraving cycle raised it; the 2× argument held at either value.)

**Decoding is normative too:** a `ClassFreeText` record's body is hex-decoded
back to UTF-8 before it reaches Engrave Text, and a `ClassPassphrase` body before
it reaches the KDF. R0 round 6 found journey (b) had no stated step doing this.
`me sysw pack` refuses a `text:` or `pass:` record whose body does not decode to UTF-8 (§5.3.3).

**Free text stays free text, whatever it says.** `me sysw pack` never encrypts it. When a `text:` record is among
the records, the sealing line says that free text is never encrypted, unless the payload is not sealed for another
reason that the line names (an md1 or mk1 it cannot confirm, or `--no-passphrase`). When the text of such a record holds what reads as a BIP-39 seed phrase (English, checksum valid), an ms1 string, or a private key
(an extended private key or WIF), `pack` prints a warning that names the record and the kind, never the text. The
class, the sealing decision, the payload and the exit status do not change.

**Classification order is normative:** the reserved prefixes are matched **before**
the existing sniffers in `Classify`. Free text is the universal fallback — any
string could be free text — so a sniffer that ran first would claim
`text:...` records whose hex body happened to parse as something else. The
prefixes are also **reserved**: a record beginning `text:`, `pass:`, `key:`,
`hash:` or `now:` that is not valid lowercase hex is `ClassUnknown` and refused,
never silently treated as free text.

**A descriptor record is the one exception to lowercase: it keeps its case.** An
extended key is base58, in which `A` and `a` are two different digits, so EPD§6.4's
"all-lowercase" does not hold for this class, on the host or on the device.

#### 5.3.2 The card-set DECODE check — now a FLAG, not a refusal (R0-I1; demoted 2026-08-12, §13 D6)

EPD§6.3's per-card-set decode requirement reaches this container as a **flag
input**, not as the refusal EPD gives it. Stating it is still not a formality:
without it the §5.3 flag is **silently defeated in exactly the case that
matters**.

`ValidMD`/`ValidMK` are **pure BCH verifiers**, so 32 bytes of seed entropy wrap
into a record that classifies as `ClassMDMK` — not secret, no flag, no offer to
erase, sitting in cleartext flash where `picotool save` reaches it with no
passphrase, on a device whose BOOTSEL is enabled by design. EPD measured that
bypass and closed it with `decodePublicSet`, whose comment names the threat: *"a
defective or third-party sealer can put seed entropy in the cleartext section."*

**The rule is `[mdmk-decode]` (§12.6), and it warns rather than refuses.** A
`ClassMDMK` record the device cannot positively confirm by reassembling and
decoding counts as SECRET for flag purposes — F1 fires on it in a plaintext
container exactly as it would on a mnemonic — and nothing is refused. This
section said "is refused" until 2026-08-12, and the review that reopened it
found the refusal was never implemented on either side and its named test (14)
was placed on a vector that could not exercise it. The demotion is not a
concession to that gap; it is what §13's ruling forces, twice over. A refusal
here is a security mechanism whose only visible effect is stopping an operator
— the class §13 demotes. And transcribed verbatim it would have refused
payloads this spec means to allow: a single `md1` card of a chunked set — the
thing `bundleFlow` legitimately seeds with — cannot reassemble alone and
therefore cannot decode. Under the flag form that card simply warns: the device
says it could not confirm the record and treats it as a secret, which is the
honest answer to a question the device genuinely cannot settle. The cost is
recorded in §13 D6: an innocent partial card set now warns too.

**WITHDRAWN 2026-08-12 — the mechanism text below transcribed `seal`'s
machinery, which this container never had.** It restructured `AdmitSection`'s
pass 3; `sysw.Open` has no passes and no `cardKey`, so there was nothing to
restructure — the review found the paragraph aimed at a function this container
does not contain. It is kept, quoted, because R1-I2's lesson — filter the
iteration, never the indices — still binds any future set-wise walk over the
record list, including `[mdmk-decode]`'s grouping:

> And pass 3 must be restructured, not merely permitted through.
> `AdmitSection`'s pass 3 sends every public record through `cardKey`, whose
> `default` branch fails closed with "record %d is not an md1 or mk1 card".
> Widening `permitted` without touching pass 3 would reject every payload the
> widening was meant to allow. Pass 3 runs over the `ClassMDMK` subset only —
> and the subset must carry its ORIGINAL indices (R1-I2).
> `groupRecords`/`cardKey`/`labelCards` are index-coupled to the full record
> list (`cardKey` returns `uniq: i + 1`), so transcribing "run over the subset"
> literally — by compacting the subset into a fresh slice and re-indexing from
> zero — backfills plate identity onto the wrong records. Filter the
> *iteration*, never the indices. The two passes are coupled and a fold that
> changed one would have shipped a container that admits nothing.

**A plaintext container carrying a secret class is flagged on screen at load**,
paired with an operator-initiated **erase this region**. The erase is a menu
item the operator chooses — not the automatic wiping machinery decision 2
rejects — so a warning has something to do besides be dismissed. *(The erase
item is unbuilt as of 2026-08-12 — the device tree has no flash-write path at
all yet; plan stage 11 owns it.)*

#### 5.3.3 Admission spelling — NORMATIVE (bughunt-1119 B1, 2026-11-23)

`me sysw pack` writes each record exactly as admitted, so admission checks the spelling that will be written,
not only its class. A record that classifies is still refused, exit 2 (`EXIT_INVALID`), when (first match wins): it contains LF or
CR; it begins or ends with whitespace; it is a BIP-39 mnemonic whose words are not separated by single U+0020
spaces; or it is a `text:` or `pass:` record whose decoded body is not UTF-8 (`tx:` bodies are bytes); or it is a
`text:` record whose text holds a character other than printable ASCII (0x20 to 0x7E) and LF, which is all the
device's plate fonts can engrave (F-706); the refusal names the record and the character's place, never the character;
or it is a `text:` record whose text is empty or holds only spaces and LF, which would leave the plate blank.
A card (`md1`, `mk1`, `ms1`, `mt1`, `mr1`) given wholly in capitals is written in lowercase before it is classified, so it gives the same payload as the card in lowercase (ruled 2026-12-25); mixed case stays refused.
The LF diagnostic’s `--as` advice applies only to library callers. On the CLI, the descriptor choice in SPEC_descriptor_input §5.1 takes precedence.
Classification itself is unchanged, and readers keep reading. The only other changes to a record's SPELLING are one byte-order mark removed from the start of an `--in` file or of stdin, and CRLF line ends in those streams; whitespace-only lines in a stream are skipped, as before. Nothing is trimmed. (The `hash:` producer rule, SPEC_hashlock_kinds §6, and `--as`'s canonical re-encode rewrite a record's form, not its spelling, and are unchanged.)

### 5.4 Flash-delivered input is digest-verified, once per payload — operator ruling 2026-08-11

**"Flash verify user input everywhere. Once per payload."**

Two clauses, and each rules something out.

**"Flash"** scopes this to payloads read from the region. **NFC is NOT covered.**
A tag carries a bare record with no header and no digest, and manufacturing one
would mean `me` printing a digest when it writes a tag plus a new
domain-separation label — `"MNEMBLOB/pub/v1"` cannot be reused over a
differently-shaped input, which is what that label exists to prevent. That is
net-new normative work for a transient delivery path, and it is **out of scope
for this spec**. See §11 for what that means the operator is *not* getting.

**"Everywhere"** means every *program*, not every *variant*: **wherever a
digest exists**, it is shown, and so it is shown to every program that consumes
from the region. The digest is not the plaintext container's consolation prize.

**A digest does not always exist.** EPD§6.6 displays one only when
`pub_len > 0`. A secrets-only sealed payload has none — see the table below and
§5.4.1's `[compared]` rule for what authenticates it instead.

**CORRECTED after R0-C2 and R0-I2. The first draft was wrong twice here.**

| container | digest shown? | what the AEAD tag covers |
| --- | :-: | --- |
| plaintext (`pub_len > 0`) | yes | no tag exists |
| sealed, with public records (`pub_len > 0`) | yes | the ciphertext, **and it binds the header and public section as AAD** |
| sealed, secrets only (`pub_len == 0`) | **NO** | as above |

**There is no digest for a secrets-only sealed payload, and that is EPD's own
rule, not a gap.** EPD§6.6: *"Displayed whenever `pub_len > 0`, sealed or not…
When `pub_len == 0` **nothing is displayed**: the digest of an empty record set
is a constant."* The first draft said the digest is shown for both variants and
every consuming program — which for the sealed variant's **main case** would
have displayed one number that every fully-encrypted payload shares. An operator
comparing it would match every time, against anything.

**And the tag's job was stated wrongly.** EPD§6.1a is normative: *"AAD = the
header AND the public section."* So the public section is covered **twice**,
deliberately — cryptographically by the tag and out-of-band by the digest — and
the first draft's "neither is redundant" was both false and the premise for a
coverage-is-complete claim that does not hold.

**What the sealed digest is actually for, in one line:** not coverage the tag
lacks, but **downgrade detection** — visible *before any key exists*, which is
the one thing an AEAD structurally cannot do.

**The systemwide container's AAD is stated here rather than by reference:**
`AAD = header ‖ public section`, bytes `[0, HeaderLen + pub_len)`, identical to
EPD§6.1a. Left implicit, an implementer could bind the ciphertext framing alone
and reopen the funds-loss path EPD§6.1a exists to close — an attacker swaps an
`mk1` for one encoding *their* xpub, the tag still verifies, and the operator
engraves a steel backup of a wallet they do not control.

**"Once per payload"** fixes the frequency. The operator compares **at load, one
time**, not once per consuming program. A payload that feeds five programs in a
session is compared once.

That has a design consequence which must not be left implicit: **the session
records that this payload's digest was compared**, so downstream screens state
the fact rather than re-asking. A screen that re-prompts teaches the operator
that dismissing the prompt is normal — the same disarming effect EPD§6.6 warns
about when it explains why `public_record_count` had to be bound in ("teaching
the operator that mismatches are normal, which disarms the single control
EPD§6.6 exists to be").

**The flag is on the payload, not the record.** Re-reading the region produces a
new payload identity and therefore a new comparison; consuming a fifth record
from an already-compared payload does not.

#### 5.4.1 Payload identity — NORMATIVE

**Defined by `[identity]` (§12.3); this section states no version of its own.**

Why it is not the EPD§6.6 digest, recorded here because R0-C2 cost a round: that
digest does not exist for a secrets-only sealed payload (`pub_len == 0`), so
every such payload would have shared one identity and a swapped payload would
have inherited the previous one's `[compared]` — a silent authentication bypass
in exactly the case that carries the seed.

Nothing else is admissible, and the alternatives are worth ruling out by name
because each looks reasonable and each fails:

| candidate | why it fails |
| --- | --- |
| a load counter | two different payloads loaded in sequence both get "compared", and the second inherits the first's flag |
| the region address | constant; every payload ever written shares it |
| a length or record count | two payloads trivially collide |
| the **displayed** 16 bytes | a truncation used as an equality key; the full digest costs nothing and is already computed |

The session stores `(identity, compared: bool)`. A record is admitted for
consumption only when `[compared]` is true for the identity it came from.
Re-reading the region recomputes the identity; if it differs, the entry is a
different payload and `[compared]` starts false.

**What sets the flag is defined by `[compared]` (§12.3's neighbour, §12.2).**
This section states no version of it. R1-C4 is why the rule needs a home at all:
it found the sealed variant's main case unusable and tests 9 and 15 mutually
unsatisfiable, because two sections had each answered the question differently.

**This section once scoped the AEAD route to strong keys. It no longer does —
see D1 in §13.** The reasoning was sound as security (a tag is worth what the
passphrase is worth, and this spec permits 22 bits) and wrong as a trade: it
made `--passphrase-ask` over secret-only records permanently unconsumable. The
rule now lives in `[compared]` (§12.2) and nowhere else.

A secrets-only sealed payload (`pub_len == 0`) displays no digest — see
`[digest-shown]` — so there is nothing for the operator to compare. What may
authenticate it instead is defined by **`[compared]` (§12.2)**, and this section
states no version of its own.

A plaintext payload has no tag, so for it the operator comparison is the only
route — which is exactly EPD§6.6's framing of what stands in for a missing tag.

**The consequence this closes:** without a content-derived identity, an attacker
who swaps the region between two consumptions gets their payload treated as
already verified — the operator would be reassured by a comparison they made
against different bytes. That is a silent authentication bypass, and it is the
whole reason identity is specified here rather than left to the implementer.

### 5.5 The overwrite payload — operator ruling 2026-08-11

**The post-engrave reminder is WITHDRAWN — operator ruling 2026-08-12 (§13
D5).** This section opened with: *after an engrave that consumed a
payload-sourced record, the device reminds the operator to overwrite the
region.* No provenance survives `take()` (`gui/sysw_session.go:71` returns a
bare record), so no engrave flow can know its input was payload-sourced — the
reminder was structurally unbuildable without reshaping the session to carry
provenance through the whole engrave pipeline, and the operator judged it not
worth that. Getting rid of a payload is operator-initiated and UNPROMPTED:
`me sysw wipe` at a host, or §5.3.2's erase item on the device. Decision 2
stands either way — never an automatic wipe. Spec test 13 is withdrawn with
this (`coverage.rs` marks it `Dropped`).

**It is NOT a container (R0-I5).** The first draft called it a "payload", which
made it subject to the format's own caps — EPD admits at most 16,450 bytes
against a 65,536-byte region, so a "max-length payload" would have left **74% of
the region untouched** and made "fills the region" false and test 12
unsatisfiable. The overwrite artefact is a **raw region image**: exactly
`RegionLen` bytes of fill, carrying no magic, no header and no records. It is
written to the region and is not parseable as a container by design — a reader
finding it sees no magic and reports "no payload", which is the correct answer.

**It is a FULL-REGION image, not a zero-length payload.** A zero-length payload
rewrites the header and leaves every byte of the old body sitting in flash,
which looks like erasure and is not. The overwrite payload fills the region, so
the previous contents are physically replaced.

`me` emits it with a chosen fill: **all zeros, all ones, or random.**

Notes that belong in the spec rather than in a reviewer's head:

- **All-ones is the erased state** of NOR flash — an erase sets bits to 1 — so a
  region written to `0xFF` is indistinguishable from one that was erased and
  never written. That is a feature if the operator wants deniability about
  whether a payload ever existed, and a bug if they want evidence that they
  overwrote deliberately. The three fills are not interchangeable and the
  documentation must say which does what.
- **Random is the DEFAULT** — decided here rather than left open. Where the goal
  is that nothing be inferable from the residue, random is the only fill that
  achieves it, and a default of all-ones would hand the operator deniability
  they did not ask for while destroying the evidence that they acted. Zeros and
  ones remain available by flag.
- This region is **raw XIP NOR with no flash translation layer**, so an
  erase-and-program rewrites the same physical cells. That is a materially
  stronger guarantee than overwriting a file on an SSD, and weaker than a claim
  that the prior contents are unrecoverable by any means. Claim the former only.
- **The device's §5.3.2 erase item performs a plain sector erase** — the
  all-ones erased state above. The three chosen fills belong to `me sysw wipe`,
  at a host: on the device the operator pressed the button themselves, so the
  deniability/evidence trade the fills exist for does not arise, and an erase
  physically resets the same cells (previous row). Added 2026-08-12, with plan
  stage 11.

### 5.6 The `me` command surface — NORMATIVE

```
me sysw pack   [--out FILE] [--in FILE] [--as descriptor|md1] [--region] [--iterations N]
               [--passphrase-words N | --passphrase-ask | --no-passphrase]
               [--allow-weak] RECORD...
me sysw wipe   [--out FILE] [--fill random|zeros|ones]
me sysw show   FILE | - | --path-stdin
```

| flag | meaning |
| --- | --- |
| `--passphrase-words N` | generate, `2 ≤ N ≤ 24`, **default 12** if no passphrase flag is given |
| `--passphrase-ask` | prompt for a user-supplied passphrase; **never** taken from argv or an env var, where it would land in shell history and `/proc`. **Since 2026-08-12 every token must be a BIP-39 English word** (`[passphrase-bounds]`, §12.5; §13 D4) — refused otherwise, naming the offending token |
| `--no-passphrase` | plaintext container |
| `--allow-weak` | **accepted and ignored**, kept so existing invocations keep working. §13 D3 demoted the refusal this flag once lifted: `me` warns and proceeds whatever the strength, so there is nothing left for it to gate. *(This row said "refuses with a non-zero exit" until 2026-08-12 — a stale pre-D3 sentence the code never followed; the review caught the row, not the code)* |
| `--in FILE` | read newline-separated records from FILE instead of argv — argv is a public channel, the same reason `--passphrase-ask` never reads it. **When `--as` is present this contract changes: `--in`/stdin are read as ONE whole document — a wallet descriptor in any of its four shapes — not newline-separated records. The single-document contract is `SPEC_descriptor_input.md` §5.1's, which governs (F-416, amended 2026-08-29)** Without `--as`, records on argv together with `--in` are refused after the argv bearer/secret guard: `me: pass records on argv OR via --in, not both`, exit 2. `--in -` reads the records from stdin (§6j J1), and still counts as `--in` for this refusal. |
| `--as` | `descriptor` or `md1`: pack a wallet DESCRIPTOR read from `--in`/stdin instead of records — the descriptor seam, **added 2026-08-29**. Admission, refusals, the identification block and the omitted-`--as` choice block are `SPEC_descriptor_input.md`'s (NORMATIVE there). `descriptor` is S2-parked in this build (F-418) and answers with that spec's §5.1 window refusal |
| `--iterations N` | PBKDF2 rounds, default 100,000 — mirrors `seal` |
| `--region` | pad the container to a full `REGION_LEN` (65,536-byte) image, tail `0xFF` — the NOR erased state, so the image is byte-for-byte what the sector holds with only the container written. The only form the delivery step below can write |
| `--fill` | §5.5; **default `random`** |

The last three `pack` flags were **added to this table 2026-08-12**: they
shipped with the implementation and the journeys review found §5.6 deficient,
not the code — `--region` is the only delivery mechanism the feature has, and
this NORMATIVE surface never mentioned it.

`me sysw pack` **prints the digest to stderr** in the EPD§6.6 display form,
because that is the value the operator writes down and compares on the machine.
Stderr, not stdout, for the reason `me seal` already prints its passphrase
there: stdout may be a redirected blob.

**AMENDED (FIX_me_pack_contents, ruling Brian 2026-12-08):** after a successful write and before the digest,
`pack` lists what it packed on stderr: `packed:   <n> record` (or `records`), then one line per record in the
order given, `          record <i>: <summary> — sealed` or `— in the clear`, with the summaries of
FIX_me_pack_contents §2.2 (for example `BIP-39 seed phrase, 24 words`). No line carries a word, character, hash
or byte of a record. `show` prints `records:  <n>` after `identity:`, where `<n>` counts the public section's
records; for a sealed container the line goes on `in the clear; the sealed section's records cannot be counted or
named without the passphrase`. A secret record in a cleartext container is shown as `secret record <i>:
<summary> — not shown`.

**`me sysw show` exists so the operator can re-derive the digest from a file
they still hold** (`me sysw show -` reads it from stdin; `--path-stdin` reads its name from stdin, §6j J1) without a machine, which is what makes the comparison a real
control rather than a number they must have transcribed correctly the first
time.

**AMENDED (FIX_me_inspection_fail_open, bughunt-1119 I8):** `show` refuses, at exit 2, a container whose
public section is not UTF-8, after the truncation check and before any identity or digest is printed. It used to
print an identity, skip the digest and the record list in silence, and exit 0. The refusal names the file offset
where UTF-8 decoding first fails. A sealed container is checked the same way: its public section is read
without a passphrase. A container with no public section has nothing to check.

- **Options before a subcommand (bh-me-I3, ruling T32, 2026-11-22).** The converter's options (`--in`, `--out`,
  `--stdout`, `--hex`, `--base64`, `--echo`, `--allow-world-readable`) may be typed before a subcommand. Each is
  honoured as if given after the subcommand when the subcommand has an option of the same name; a path option
  also given after the subcommand with a different value is refused, exit 2; an option the subcommand does not
  have is refused, exit 2. Nothing is read or written before these checks. The texts are FIX_me_cli_arg_contract
  §4.
- **Printed commands (bh-me-I11, 2026-11-22).** A path printed inside a command (`re-print it with: me sysw show
  …`, and `seal`'s `load:  picotool load --verify …`) is one shell word: plain paths print as is, a leading `-`
  gets `./`, anything else is single-quoted, and a path that is not UTF-8 or carries a control character or a backslash prints
  the placeholder `<the file you just wrote>`.
- **Failed writes (bh-me-I4, ruling T6, 2026-11-24).** This holds for every `me` command, not only `sysw`.
  Every stdout write is flushed and checked. A reader that closes the pipe early only stops the output; the exit
  code is the command's own. Any other stdout write error (a full disk, a read-only stdout), from a command or
  from `--help`/`--version`, prints `me: cannot write the output: <error>` as the last stderr line and exits 32;
  nothing the command would print after it is printed, so no digest card follows a failed write. An `--out` (or
  `--manifest`) write that fails prints `me: cannot write the output: the <--out|--manifest> file: <error>` and exits 32. `me` then
  looks at the path again: if a regular file was there and is still the same file with the same size and
  modification time, the line ends `. It is unchanged.`; if nothing was there and nothing is there now, it
  ends `. Nothing was written.`; otherwise (a device, or a standard-stream name such as `/dev/stdout`, which is
  written into the open stream) it says nothing about the disk. These replace exit 2 for a failed write.
- **The script contract (§6j J3, J4, J6, J8; FIX_stdio_contract, 2026-12-09).** This holds for every `me`
  command. `--out -` is no `--out`: stdout, every stderr line, every gate and the exit code are those of the
  command without `--out`. A root `--out -` leaves a subcommand's filename in effect. For `bundle`,
  `--manifest -` writes JSON to stdout, as when omitted. Use `--manifest ./-` for a literal dash filename.
  With no real destination, `seal`, which never writes to stdout, refuses it (exit 64, `me: seal needs --out
  FILE: the UF2 is never written to stdout (--out - is stdout and does not count)`). An `--out` or `--manifest`
  that is the same file as the `--in` file (the same path, a symlink or a hard link) is refused before the input
  is read (exit 8, `me: the <--out|--manifest> file and the --in file are the same file (the same path, a symlink
  or a hard link), and me does not write into a file it reads its input from. Write to a new name.`); stdin is
  never that file. Replacing an existing regular file prints `me: replaced <path>` right after the write, the
  path as one shell word as printed commands are (`me: replaced the <--out|--manifest> file` where that word
  would be the placeholder). One leading U+FEFF is removed from the text the converter, `bundle`, `seal` and
  `sysw pack` read from `--in` or stdin. A stdin read at a terminal first prints `me: reading <what> from
  stdin — end with Ctrl-D.`, then ` (Or give it with --in FILE.)` where `--in` reads the same input. No read turns echo off:
  what is typed is shown (owner ruling 2026-12-09). `me seal` removes one CR before each LF of its input (a CRLF
  file; §6j J4). The <what> table is FIX_stdio_contract D10.

Subcommands sit under `sysw` rather than beside `seal` so that no invocation can
produce a systemwide container while the operator believes they are producing a
Sealed Payload one, or vice versa. The two features are frozen apart
(decision 1); their command surfaces are too.

**How the image reaches `0x10D00000` — recorded 2026-08-12, REHEARSED 2026-08-12.**
The journeys review found the delivery step named nowhere: spec, plan and the
device's own error string all stop short of the command that writes the region.
It is:

```sh
me sysw pack --region --out payload.bin RECORD...
picotool load --verify payload.bin -t bin -o 0x10D00000   # machine in BOOTSEL, laptop power
```

`me sysw wipe --out` emits the same-shaped image for the same second command.

This paragraph used to end "**Rehearse it before it reaches operator
documentation**" — the `-t bin -o` form was transcribed from `picotool`'s
documented surface rather than performed, because EPD delivered a UF2 and this
container delivers a raw image. **It has now been performed.** The engraver
carries a payload written this way, and the device displays the digest
`me sysw show` prints for it on the host. So the constraint is discharged and
the command may appear in operator documentation; it does, in
`design/journeys/SeedHammer-II-load-payload-journey.pdf`.

**Note who is writing.** This is the HOST driving the RP2350 bootrom over USB
with the machine in BOOTSEL. The firmware never writes flash (§13 D10), and
nothing here changes that — including `me sysw wipe`, whose output is delivered
by the same second command. There is no device path to either.

## 6. Passphrases

Three modes in `me`: **none**, **user-supplied**, **generated N words** (default
12, min 2, max 24). Since 2026-08-12 the user-supplied mode is narrowed to
BIP-39 English words — `[passphrase-bounds]` (§12.5), §13 D4.

### 6.1 What each length buys

At `seal`'s `MinIterations` (100,000 PBKDF2-SHA256), 2048-word list, expected
work = half the keyspace. Model: one high-end GPU ≈ 10¹⁰ SHA-256 compressions/s,
and PBKDF2 costs ~2 compressions per iteration, so ~200,000 per guess ⇒ **~50,000
guesses/s per GPU**. The rate is an order-of-magnitude model, not a measurement;
the *shape* — a `[cliff]` between 4 and 5 words — survives an order of magnitude in
either direction, which is the only property the rule in §6.2 rests on.

| words | bits | one GPU | 100 rented GPUs |
| --- | --- | --- | --- |
| 2 | 22 | **42 seconds** | **0.4 seconds** |
| 3 | 33 | 24 hours | 14 minutes |
| 4 | 44 | 5.6 years | 20 days |
| **5** | **55** | **11,400 years** | **114 years** |
| 6 | 66 | 2.3×10⁷ y | 2.3×10⁵ y |
| 12 *(default)* | 132 | 1.7×10²⁷ y | 1.7×10²⁵ y |

**Entropy falls off sharply between 4 and 5 words**, which is where §12.1's
threshold came from. A 2-word passphrase is not weak
protection; it is none — 42 seconds is less time than it takes to type it.

**But `[cliff]` counts words, not bits.** This table describes what *uniform
generation* buys. It is not the gate and must not be read as one: a five-token
degenerate passphrase sits at zero bits and is `[cliff]`-above.

### 6.2 The rule — and the metric it needs, which the first draft omitted

**Over secret content, a passphrase that is not `[cliff]`-above makes `me`
print a warning** — it once *refused* without `--allow-weak`; demoted, §13. Public-only content is unrestricted. `me` always prints
what the choice bought; the device flags at load when secret material is
protected by less than `[cliff]`.

The warning attaches to the **outcome**, not the mode — so no-password, weak
password and plaintext are one control rather than three special cases. This is
consistent: the operator has already permitted unencrypted secrets in flash with
a flag, and a 2-word passphrase is strictly stronger than that.

#### 6.2.1 How strength is computed — NORMATIVE

An earlier version of the rule above named its own threshold in bits. That was
measurable for a
*generated* passphrase and **meaningless for a user-supplied one** —
`correct horse battery staple` has no word count in the wordlist sense and
`Tr0ub4dor&3` has none at all. The first draft of this spec stated the gate in
units that only apply to one of the three modes, which left the condition
undefined for another. This closes it:

**The gate is `[cliff]` (§12.1) — a word count over the normalised string —
and NOT the mode.** This table is retained for what each mode is worth, which is
a different question:

| mode | entropy | `[cliff]`? |
| --- | --- | --- |
| generated, N words | exactly `11 × N` bits, drawn uniformly | above iff `N ≥ 5` |
| user-supplied (since 2026-08-12: BIP-39 words only, §13 D4) | not estimated; see below | by §12.1's count, exactly as generated. *(The pre-D4 ASCII mode was **below, always** — its tokens were not wordlist entries)* |
| none | 0 bits | below |

**R3-C2 is why this is stated as deference rather than as a second
definition.** An earlier version defined the threshold here by mode and bits
while §12.1 defined it by word count, so `me` would have sealed a user-supplied
five-word payload as above-`[cliff]` while the device refused it as below — a
permanently unconsumable payload when secrets-only.

**User-supplied is not estimated, and that is the point.** Every estimator for
human-chosen passphrases is either a dependency with its own failure modes or a
charset-times-length formula that scores `Tr0ub4dor&3` far above
`correct horse battery staple` and is wrong about both. `passphrase.rs` already
records the honest number — human-chosen is "worth 25–35 bits — one rented GPU,
minutes" — and that entire range is far below what generation buys, so any
faithful estimator returns the same answer for every input. Under `[cliff]` the
question does not even arise: a user-supplied ASCII passphrase is below it by
definition. *(CORRECTED 2026-08-12: that last sentence was true of the mode it
was written against. Since §13 D4 every user-supplied token is a wordlist
entry, so `[cliff]` follows the count — a user-supplied five-word passphrase is
above it, and host and device agree for the same reason they agree about
generated ones: §12.1 is a pure function of the normalised string. The
no-estimator argument above is untouched; word choice is still human, so the
entropy is still not estimated.)*

**And an estimator here would have to model that CASE IS DISCARDED before
hashing.** `seal.NormalisePassphrase` is
`strings.ToLower(strings.Join(strings.Fields(s), " "))` (`seal/open.go:76`), so
`Tr0ub4dor&3` and `tr0ub4dor&3` are the same passphrase and `a  b` is `a b`.
That is the *same* mechanism that lets the two keyboards agree byte-for-byte, so
it cannot be dropped without breaking 8a. It is harmless for generated word
passphrases, which are already lowercase, and silently weakening for a
user-chosen mixed-case one — **so it must be stated where the operator chooses
their own.**

So the deterministic rule an implementer transcribes — **stated in terms of
`[cliff]`, not of mode, because R4-I1 caught this blockquote still gating on
mode and giving `me` the opposite answer to §5.6 on a user-supplied
five-BIP-39-word passphrase:**

> **Secret content + a passphrase that is not `[cliff]`-above ⇒ `me` prints a
> warning and proceeds** (§13 D3; it once refused).

`me` prints the strength either way — the normalised word count and which side
of the threshold it lands on (`strength: 12 words — at or above the threshold`)
— a consequence of `[cliff]` (§12.1), not a separate judgement, and since §13
D4 the same computation for every mode.

#### 6.2.2 Host and device must agree on what is ENTERABLE — NORMATIVE

Three host/device mismatches of the R0-C4 shape — the host seals what the device
cannot accept — two found by review and one by measurement:

| constraint | value | why |
| --- | --- | --- |
| character range | `0x20`–`0x7E` only | The device's real constraint: `passphrase.ValidatePassphrase` rejects anything else as `ErrNonASCII`, so a UTF-8 passphrase would seal and never open. **The next row rejects the same function's `MaxLen`, and the two are not in tension (R2-N1):** the range is about what entry can represent, while `MaxLen = 100` is by its own comment "a plate-capacity limit chosen for legibility" — a fact about steel, not about typing. Take the constraint that is about entry; reject the one that is about a plate. **Subsumed 2026-08-12 by `[passphrase-bounds]`' token rule (§13 D4)**: every token a BIP-39 word, so the live alphabet is lowercase a–z plus the separator; the range stands as the outer bound entry surfaces were sized against |
| length cap | **exactly 215 bytes** over the NORMALISED string, host and device | An inequality is not a spec (R2-I3): "≥ 215" on the host and "≥ 215" on the device can be two different numbers — the R0-C4 shape inside the section named after it. 215 is the measured maximum (24 words × 8 characters + 23 separators; a 12-word passphrase already reaches 107), and it bounds the **user-supplied** mode too, which otherwise had no derived bound at all. `passphrase.MaxLen` is 100 and does not apply — see the row above |
| checksum | never required (§8b) | else 15 of 16 default draws are unopenable |

`me` enforces the identical range and cap at creation. *(Declared on both sides
and enforced on NEITHER until 2026-08-12 — the journeys review found
`PASSPHRASE_MAX`'s only references were the constant, a const assertion and an
arithmetic test, and measurement confirmed it. The cap and §13 D4's token rule
are now checked at `pack`.)*

**Do not call `passphrase.ValidatePassphrase` on this path.** It bundles the
range with `MaxLen = 100`, so calling it to get the range imports the cap this
spec rejects. Take the range; write the check.

**And the device's buffer must be sized for the maximum, not the default
(R1-I3).** `passphraseBytes`' capacity was chosen for twelve words. A 24-word
passphrase regrows it, and the regrow **orphans an unwipeable copy of a
seed-equivalent secret** — the same defect class as the `secret[:n]` residue
already in `FOLLOWUPS.md`, and one the operator's 2..24 range creates.

> **The buffer is allocated once at exactly `[passphrase-bounds]`' 215 bytes
> (§12.5) and never regrows.** Identical reasoning to `passphrase.rs`'s `normalise`, which
> pre-counts precisely so "a `String` that reallocates mid-build orphans the
> partially-written copy."

#### 6.2.2a Residue on these paths is ACCEPTED, and the no-regrow rule is not a wipe claim (R2-I2)

`seal.NormalisePassphrase` takes and returns a Go `string`
(`seal/open.go:76`), so the free-text path necessarily holds a seed-equivalent
passphrase in allocations nothing can scrub — the exact shape `passphraseBytes`
exists to avoid.

**Scope: this section is about the systemwide paths only** (§8a's free-text
entry and the §6.2.2 buffer), not about the Sealed Payload program, which is
frozen and keeps its own residency rules. R4-M8 asked for that clause twice; it
was missed twice.

**This is consistent with decision 2, not a violation of it.** These programs
are the non-wiping class: they leave secret material resident with no timer
behind them, by the operator's explicit ruling and by EPD§2.2 item 12 before it.
The spec therefore does **not** claim the passphrase is wiped on these paths,
and the §6.2.2 no-regrow rule is **not** a wipe guarantee. Its narrower job is
to avoid a *gratuitous* second copy — one the code would orphan for no reason —
which is worth having even where the first copy persists.

Anything stronger belongs to F-124, not here. A spec that implied these paths
scrub would be making F-123's mistake about a different control.

#### 6.2.3 What the operator is told

`me` prints, and the device shows before the KDF runs, that a user-supplied
passphrase is **lowercased and whitespace-collapsed** before hashing. An
operator who chose a mixed-case passphrase is otherwise never told that half of
what they chose was discarded. *(The device half is MOOT since §13 D4: the word
keyboard cannot produce a character normalisation would change. The `me` half
stands — an operator can still type `Abandon About` at the prompt — and is
unbuilt as of 2026-08-12.)*

### 6.3 Consequence: `is_valid` changes, and what replaces the typo screen

`is_valid` is `Mnemonic::parse_in(...).is_ok()` — it accepts only 12/15/18/21/24
words **with a valid checksum**; a random 12-word draw passes about one time in
sixteen. Arbitrary N requires drawing words directly from the wordlist rather
than via `Mnemonic::from_entropy_in`, and a changed validity rule.

EPD§8.1 requires host and device to produce **byte-identical KDF input**, so both
sides move together.

The passphrase remains "used ONLY as a passphrase: never seed entropy, never
derives a wallet", so a non-mnemonic word sequence is legitimate here.

**What is LOST, and what replaces it (R0-N1).** `Mnemonic::parse_in` also
validates the BIP-39 checksum, which today catches a mistyped word *before* the
~31 s KDF and reports a typo rather than "wrong passphrase". Dropping the
checksum drops that screen: with arbitrary N there is no checksum to fail, so
every typo becomes an indistinguishable failed unlock after a half-minute wait.

**Replacement, NORMATIVE:** every entered word is checked against the 2048-word
list at entry — the word keyboard already does this for seed entry
(`bip39.ClosestWord`) — so a *non-word* is rejected at the keystroke, before the
KDF. What is genuinely unrecoverable is a valid word in the wrong place, which no
checksum-free scheme can catch and which the operator documentation must say
plainly rather than leave as a surprise after 31 seconds.

## 7. Verification

**The hash and the plate verify defend opposite ends of the pipeline.** The hash
proves the right bits went *in*. Verification proves the right words came *out,
on steel*. No amount of input integrity says anything about the second, and this
machine's output end demonstrably fails: the tilde-plateau artefact was a loose
Y-axis screw, `EngraverStats` counts stalls because steppers stall, F-83 accepts
that a plate under the needle cannot be protected, and the font work exists
because a glyph can lose its identity to one scratch.

### 7.1 The menu is always offered, and never forced — operator ruling 2026-08-11 (R0-C3)

**REPLACES the first draft, which gated the menu on "the operator compared the
hash".** R0-C3: the device **cannot observe that**. §5.2 says so itself — the
machine has no idea what the operator wrote down; it sees a button press. So the
first draft let a *dismissed* prompt buy a weakened verification, and made one
defence unlock the other after §7 opens by declaring them independent.

**Operator ruling:** *"User shouldn't be prompted to verify something
unnecessarily and should be given option to bypass verification or insist
without proof verification was performed by eye and passed."*

So:

- **The menu is offered regardless of source.** No gate, because there is no
  gate the device can honestly evaluate.
- **Bypass is a menu option**, not a hidden escape.
- **"Read only" is an operator ASSERTION.** The operator declares they checked
  by eye and it passed; the device records the declaration and does not pretend
  to have confirmed it.

#### 7.1.1 Verification provenance — NORMATIVE

Because two of the options produce a result the device did not compute, the
outcome carries its provenance, exactly as a record carries its source (§3.2):

| outcome | meaning |
| --- | --- |
| `device-compared (every word)` | the device compared all words |
| `device-compared (N of M)` | the device compared a subset; §7.3 gives the rate |
| `operator-asserted` | the operator declared a by-eye check passed |
| `not verified` | bypassed |

**Nothing may render any of these as the bare word "verified".** An operator
assertion and a device comparison are different facts, and collapsing them is
the same over-claim F-123 was filed against — this time about the plate rather
than the wipe.

### 7.2 The menu

The operator chooses the depth. Labels carry the effort; the panel does not
carry the statistics.

| menu label | words typed |
| --- | --- |
| every word | all |
| even words / odd words | half |
| 6 words | 6, chosen at random |
| 3 words | 3, chosen at random |
| read only | none — the operator compares by eye, and ASSERTS the result (§7.1.1) |
| skip | none — verification is **bypassed**; outcome is `not verified` |

The `skip` row is normative and R1-I1 is why: §7.1 calls bypass "a menu option,
not a hidden escape", and without a row for it §7.1.1's `not verified` outcome
is unreachable by any path an implementer transcribing this table would build.

**Scope, stated 2026-08-12 so an implementer does not have to guess.** This
menu binds the WORD-PLATE verify — a plate whose engraved content is the words
themselves (Backup Wallet's mnemonic plates). The bundle verifies
(`singleSigVerifyFlow`, `multisigVerifyFlow`) RE-DERIVE, and a re-derivation
needs every word: their full re-entry is arithmetic, not a depth this menu
could relax. Decision 9 still governs them — they are chosen from a menu and
never forced. As of 2026-08-12 no word-plate verify exists at all (the journeys
review, J-G: zero hits for this section's labels or provenance strings in the
device tree); plan stage 12 owns it.

#### 7.2.1 Selection — NORMATIVE

- **`even words` / `odd words`** are 1-indexed over the engraved word list:
  *even* is words 2, 4, 6, …; *odd* is 1, 3, 5, …. Stated because "even" is
  ambiguous between the two indexings, and an implementer picking the other one
  produces a verify that silently checks the complement of what the label says.
- **`6 words` / `3 words`** are drawn **without replacement**, uniformly, from
  all positions.
- **The draw is fresh for every verification attempt.** If the operator fails
  and retries, a new set is drawn. A fixed set would let a second attempt pass by
  reciting the same positions, which is a memory test rather than a plate check.
- **The RNG is the device's CSPRNG**, the same source seed entropy comes from —
  never a counter, a tick, or a hash of the mnemonic. A predictable draw lets an
  attacker who controls the plate know which positions go unchecked.
- **On a 12-word seed, `6 words` and `even words` are equal in strength** (both
  50%, per §7.3) and both are offered anyway, because removing an option on some
  seed lengths and not others is a worse surprise than a redundant one.

### 7.3 Detection rates — for the documentation, not the panel

P(catching a mis-cut plate), by how many words the machine got wrong:

| check | 12-word: 1 | 2 | 3 | 24-word: 1 | 2 | 3 |
| --- | --- | --- | --- | --- | --- | --- |
| 3 words | 25.0% | 45.5% | 61.8% | **12.5%** | 23.9% | 34.3% |
| 6 words | 50.0% | 77.3% | 90.9% | 25.0% | 44.6% | 59.7% |
| even/odd | 50.0% | 77.3% | 90.9% | **50.0%** | 76.1% | 89.1% |
| every word | 100% | 100% | 100% | 100% | 100% | 100% |

Two facts the operator documentation must state plainly:

- **A 3-word check on a 24-word seed catches a single wrong word 12.5% of the
  time.** A pass has taught the operator very little.
- **"Read only" is the one option whose rate cannot be stated**, because the
  human is the comparator. The docs must say so rather than assign it a number
  it has not earned.

### 7.4 The rule that is not negotiable

**The session cache must never answer a verification prompt on the operator's
behalf.** "Read only" is a choice made at a menu; it must not become something
that happens because a secret was already in memory. Otherwise verify compares
the engrave source against itself and passes unconditionally — certifying a
*wrong plate* as good, silently. A test asserts a cached secret cannot reach a
verify comparison.

## 8. Testing

### 8.1 Rules this follows

- Widened admission lands in **Rust with vectors first**; Go is a port.
- **Mutation testing**, because this repo has found five false-passing tests by
  breaking code and none by reading it.
- Every machine-checkable claim in this spec is checked before a reviewer sees
  it (build gate).

### 8.2 The emulator gap — must be closed as part of this work

`cmd/emu`'s `NFCReader()` returns nil: "this emulator has no tag source." If NFC
becomes a first-class secret path for the eight (now nine) programs, **the tool used to qualify
screens is blind to the new path.** `platform.go` already sketches the fix — "a
syscall/js read of `location.search` or a JS global set from the host page —
nothing here forecloses that." Build it, so the path is walkable in a browser
rather than only on hardware.

### 8.3 Named tests

1. A cached secret cannot reach a verify comparison (§7.4).
2. A wrong word at any position *included* in a check is caught.
3. Random word selection is uniform and re-drawn per verification.
4. A plaintext container carrying a secret class raises the flag.
5. `me` warns on not-`[cliff]`-above + secret and proceeds, exit 0, flag or no
   flag; `--allow-weak` is accepted and ignored. *(Read "refuses without the
   flag" until 2026-08-12 — a §13 D3 leftover in this list; the test asserts
   the demoted behaviour so the refusal cannot creep back.)*
6. Host and device produce byte-identical KDF input for an arbitrary-N
   passphrase.
7. A blob written to the wrong region is refused on magic, not half-parsed.
8. Structural failures never emit the words "payload unreadable" (§5.2).
   **The assertion is against `gui`, not `seal` (R0-M2)** — the phrase is a UI
   string and lives in the flow layer, so a test scoped to `seal` cannot fail
   and would be a false pass.
9. The digest is displayed **wherever one exists** (`pub_len > 0`), for every
   program that consumes from the region (§5.4). A program that consumes
   payload-sourced input without a satisfied `[compared]` fails. **This test and
   test 15 must both pass**: 15 asserts no digest for `pub_len == 0`, and a
   version of this test asserting "always displayed" makes the pair
   unsatisfiable (R2-C1).
10. The digest is compared **once per payload**: a second program consuming from
    the same loaded payload does NOT re-prompt, and re-reading the region DOES.
    A test that only checks the first consumption cannot tell these apart.
11. The overwrite payload **fills the region** (§5.5): after writing it, no byte
    of the previous payload remains. A zero-*length* payload must fail this test
    — it is the defect the requirement exists to prevent.
12. Each fill — zeros, ones, random — produces the region it claims to, and
    all-ones is byte-identical to an erased region.
13. **WITHDRAWN 2026-08-12 (§13 D5)** — was: the post-engrave overwrite
    reminder fires after a payload-sourced engrave and not after a typed one.
    The number stays so the 1..23 ids stay stable; `coverage.rs` marks it
    `Dropped`.
14. **(R0-I1; demoted §13 D6)** A BCH-valid `md1` carrying non-decodable
    entropy is UNCONFIRMED under `[mdmk-decode]` (§12.6): it loads, counts as
    secret for flags — F1 in a plaintext container — and is never refused.
    Asserted against the real reassembler (`md.Reassemble` in Go, the decoders
    `decode_public_set` already drives in Rust), not a hand-built fixture; and
    the confirming direction is pinned too — a decodable set raises nothing.
    Test 4 cannot catch this: it constructs a record that classifies as secret,
    and the defect lives entirely in records that do not. *(Until 2026-08-12
    this test was falsely placed on vector S-I, a VALID `md1` that could not
    exercise it — the placement passed the every-test-is-placed gate while
    covering nothing.)*
15. **(R0-C2)** A secrets-only sealed payload (`pub_len == 0`) displays NO
    digest, and two different such payloads have DIFFERENT identities (§5.4.1).
    A test asserting only the first half passes on the bypass.
16. **(R0-C1)** No verify flow can reach a payload-sourced secret — asserted
    structurally. **The match must be on the identifier, not a substring
    (R1-N1)**: `seedEntryFlowTypedOnly` contains `seedEntryFlow`, so a
    `strings.Contains` assertion fails on a correct implementation. Parse the
    AST and compare `*ast.Ident` names, as `gui/plate_hook_test.go` already
    does.
17. **(R0-C3)** An operator-asserted verification is never rendered as
    "verified"; the four provenances of §7.1.1 are distinguishable in whatever
    the flow records and displays.
18. **(R0-I2)** The systemwide container's AAD is `header ‖ public section`: a
    payload whose public section is altered after sealing fails to open —
    **and the alteration must be one that survives the structural checks
    (R1-M2)**, or the test passes because the payload was refused before the
    AEAD ran and proves nothing about the AAD. Alter a record to another
    *valid* record of the same class and length.
19. **(R1-C2)** A uniformly generated N-word passphrase is enterable for every
    `N` in 2..24, including every `N % 3 == 0`. Draw many; a test using one
    fixed passphrase passes 1 time in 16 by luck.
20. **(R1-C4, superseded by §13 D1)** A secrets-only sealed payload is
    consumable whatever its passphrase. This test once asserted the opposite and
    was mutually unsatisfiable with test 23.
21. **(R1-I3)** The passphrase buffer never regrows: entering 24 words leaves no
    orphaned copy. Assert on the buffer's identity, not on its contents.
22. **(§8c)** A `done` press mid-passphrase yields a confirmation naming the
    SHORT count, not the intended one — the truncation is visible before the
    KDF.
23. **(§13)** A secrets-only sealed payload opens and its records are usable
    **whatever the passphrase** — the demoted rule, asserted so it cannot creep
    back. An earlier spec refused this case, and R0 round 5 measured that it
    made `--passphrase-ask` over secret-only records permanently unconsumable.
24. **(§14b, added 2026-11-22)** Every `string_vectors` row of
    `design/vectors/sysw_mr_v1_vectors.json` classifies as its `class`, and an
    `Unknown` row reports its `reason`, in me's Rust and in the fork's Go port.
    The `upper` row is the one where the container and `mr` disagree on purpose.
25. **(§14c)** Every `set_vectors` row gets its `pack` verdict, `reason` and
    `detail`, in Rust and in Go. `complete-reversed` passes: order inside a
    card is free. `framing-only` passes: the container does not decode a card
    (STOP-1).
26. **(§14d)** Every `kit_vectors` row gets its `kit` verdict, `reason`,
    `detail` and, when eligible, its `cards` (kind, string count, begins,
    ends) in order, in Rust and in Go.
27. **(§14h)** `me sysw pack` prints each §14g sentence with me's record
    form and exits 2 for every string and set refusal; it prints the kit
    warning line and exits 0 for each kit-only reason; a payload holding no
    mr1 string prints neither. A set whose chunks are given around a secret
    record packs (they are adjacent in payload order).
28. **(§14d)** Admission: Engrave Bundle admits `ClassMr` and no other
    program does; the oracle test of §3.3.2 reconciles the new column. The
    Sealed Payload container still refuses an mr1 record.
29. **(§14e)** The payload menu offers ENGRAVE KIT, with the lead
    "Engrave kit now (N cards, M plates)?", exactly when the kit rule passes;
    a payload whose kit rule fails shows "Kit Refused" with the reason
    sentence and today's menu; a payload with no mr1 string shows today's menu
    unchanged, on a second opening of the menu too. Each case is asserted, so
    the offer is tested both met and violated.
30. **(§14e)** The kit door: starting at card k cuts cards k to N in order,
    every plate TEXT ONLY with its two marks; Back at a plate before the
    card's plate 1 is cut returns to the list with no modal; Back after it
    shows the paused text; a card all of whose plates were cut is marked
    " (cut)" for the rest of the session and after a reload is not.
31. **(§14f)** The Refugium build adds its warning line exactly when a
    loaded payload, plaintext or sealed, holds a genuinely secret class:
    plaintext, directly after the F1 line; sealed, as the last line (alone on
    a strong-passphrase payload), each followed by KEEP / UNLOAD; an
    unconfirmed md1/mk1 alone does not raise it; the default build never
    shows it.
32. **(§14e)** M in the lead equals the number of plates the kit door cuts
    when started at card 1 and run to the end: the planner and the engraving
    use one geometry, marks included.

## 9. Open items

| # | Item | Owner |
| --- | --- | --- |
| ~~O1~~ | ~~Flash address~~ — **RESOLVED 2026-08-11: `0x10D00000`** | — |
| ~~O2~~ | ~~Which keyboard the unlock screen uses~~ — **RESOLVED**: `unlockPassphraseFlow` returns a `bip39.Mnemonic` on the WORD keyboard and enforces `!m.Valid()`. A defect, not a question. It did NOT remove a passphrase mode (R2-M2) — the mode was restored (§8) and the resolution is a NEW unlock flow (§2.2 item 8) | — |
| O3 | Record class name and encoding for free text | R0 / Rust |
| O4 | `me` subcommand surface for creating a systemwide payload, and for the §5.5 overwrite payload | R0 |
| ~~O5~~ | ~~NFC digest domain separation~~ — **DISSOLVED 2026-08-11**: the operator scoped digest verification to FLASH, so no NFC digest is specified (§5.4) | — |
| ~~O6~~ | ~~Default fill~~ — **DECIDED: `random`** (§5.5, §5.6). Round 0 endorsed it; R1-N2 noted this row still described it as open | — |

## 10. Follow-ups filed with this spec

- **F-123** — the documentation implies the wiping class is meaningfully safer
  than it is. Operator ruling 2026-08-11: fix the docs.
- **F-124** — remedy Sealed Payload's security failures. Deferred deliberately;
  Sealed Payload is frozen for this cycle.

## 11. What this spec does NOT claim

- It does not claim the machine becomes safer. It adds convenience to programs
  that were already the non-wiping class, and it adds a **durable** plaintext
  resting place for secrets that did not previously exist. NFC is transient — a
  tag crosses the reader once; flash persists until overwritten, on a device
  whose SWD port is readable and whose BOOTSEL is enabled by design.
- **NFC-delivered secrets get no integrity check whatsoever.** §5.4 scopes
  digest verification to flash, so a tag's contents are admitted on their
  classification alone — nothing stands behind them, and the operator has
  nothing to compare. Flag F4 says so on screen at the point of use. This
  fulfils §5.4's forward reference, which R0-M3 found unfulfilled.
  **The §5.5 overwrite artefact is the mitigation for the flash case, and
  applying it is something the operator must INITIATE — since 2026-08-12
  nothing even reminds them (§13 D5).** A spec that counted it as protection
  would be making the same mistake F-123 was filed against: describing a
  control by its intent rather than by what it does when nobody runs it.
- **Since §13 D6, a BCH-valid `ClassMDMK` record carrying non-decodable entropy
  LOADS**: `[mdmk-decode]` (§12.6) flags it as an unconfirmed secret rather
  than refusing it. An operator who dismisses that warning has stored
  undeclared seed entropy in cleartext flash. The claim here is the warning,
  never protection.
- **An mr1 record is checked for its framing, never decoded as a card**
  (§14b, §14c; STOP-1, RULED: Brian 2026-11-22). A writer other than `mr` can put up to 50
  bytes of anything, seed entropy included, in a BCH-valid mr1 string, and it
  loads as `ClassMr`: not secret, no flag beyond F3. The kit door refuses a
  broken or mixed card; it does not prove a card is a card.
- **A `tx:` record sits in the public section; it is engraved in plaintext**
  (architect ruling 2026-11-24, E3). A `tx:` record is a transaction engraved
  in plaintext steel, so the public section adds no reader; the transaction
  cycle's own spec governs it.
- It does not claim the operator-compared hash detects tampering unless the
  operator actually compares it.
- It does not change what protects the operator, which remains **physical
  custody**.

## 12. Normative definitions — the single source for each rule

**This section exists because four R0 rounds found the same defect: one rule
stated in several places, corrected in one of them, and left standing in the
others.** Five sites defined "the cliff"; two of those were written by the very
fold that redefined it. Enumerating invariants could not keep up, because it
required remembering the rule that had just been forgotten.

So from here: **every rule below is defined HERE and nowhere else.** Any other
section that needs one references it by name — `[cliff]`, `[compared]` — and
states no version of its own.

`scripts/spec-check.py` **helps, and is not sufficient** — R0 round 5 measured
it at 3 kills in 11 mutants. It forbids the bare governed term, which stops a
restatement that *names* the rule; it cannot stop one that paraphrases the rule
without ever writing the word. An earlier version of this paragraph called a
second definition "a build failure, not a review finding", which was the third
over-claimed control in this cycle and the same habit F-123 was filed against.
The gate is a safety net under a discipline, not a replacement for it.

### 12.1 `[cliff]`

**A normalised passphrase is ABOVE THE CLIFF if and only if it consists of five
or more whitespace-separated tokens, every one of which is in the BIP-39 English
wordlist. Otherwise it is below.** Operator ruling 2026-08-11.

It is a **pure function of the normalised string** (§6.2.1's normalisation), so
host and device compute it identically with no shared state, no header field and
nothing attacker-controlled. That is the whole reason it is a word count: an
entropy threshold would have to be recorded somewhere the device could read, and
any such field is attacker-controlled.

**IT IS A SPEED BUMP, NOT A STRENGTH MEASURE, AND NOTHING MAY DESCRIBE IT AS
ONE.** `abandon abandon abandon abandon abandon` is five wordlist tokens, carries
**zero** entropy, and is above the cliff. This is deliberate: these programs are
the lower-assurance branch (decision 2, EPD§2.2 item 12) and the operator's
ruling was explicit that only modest effort goes into safety here.

Two consequences that follow mechanically and have caught this spec out:

- **Every user-entered non-BIP-39 password is below the cliff**, by operator
  ruling and by the definition — a free-text ASCII passphrase contains tokens
  that are not wordlist entries.
- **`correct horse battery staple` is BELOW the cliff.** Measured against
  `bip39/wordlist.go`: `correct` and `horse` are wordlist entries; **`battery`
  and `staple` are not.** It is 2-of-4, not 4-of-4. This spec used that phrase
  repeatedly as its illustration of a four-word passphrase, which was wrong on
  its own terms.

§6.1's bits table is **information about what generation buys**, not this gate.
The two must never be conflated: bits describe entropy, `[cliff]` counts words.

### 12.2 `[compared]`

**A payload's `compared` flag is set by EITHER:**

- **the operator comparing the displayed EPD§6.6 digest**, which exists only
  when `pub_len > 0`; **or**
- **any successful AEAD open**, whatever the passphrase.

**DEMOTED 2026-08-11 (operator ruling; see §13).** An earlier version scoped the
AEAD route to `[cliff]`-above passphrases, so a forgeable open under a weak one
could not count as authentication. That is a security property and it cost a
workflow — R0 round 5 measured the consequence, and it is worse than it looks:
`me sysw pack --passphrase-ask` over secret-only records closes **both** routes
at once (no digest exists at `pub_len == 0`, and §12.1 puts every user-entered
non-BIP-39 password below the threshold), so **the very mode decision 8 fought
to restore produced a payload no device could ever consume** — while `me` exited
0 and warned nothing.

The operator's criterion here is workflow, not security. So: an open is an open.
Flag F2 still tells the operator the payload was weakly protected, and they
proceed.

### 12.3 `[identity]`

`SHA-256("MNEMSYSW/id/v1" ‖ 0x00 ‖ the region bytes as read, bounded by the
header's declared total)` — the full 32 bytes.

**Not the EPD§6.6 digest**, which does not exist when `pub_len == 0` and would
therefore give every secrets-only payload one shared identity, letting a swapped
payload inherit a previous one's `[compared]`.

### 12.4 `[digest-shown]`

**The EPD§6.6 digest is displayed wherever one exists — that is, whenever
`pub_len > 0` — and nowhere else.** EPD§6.6's own rule: when `pub_len == 0`
nothing is displayed, because the digest of an empty record set is a constant
that every such payload would share.

### 12.5 `[passphrase-bounds]`

| bound | value |
| --- | --- |
| tokens | **every whitespace-separated token of the NORMALISED string is a BIP-39 English word** — narrowed 2026-08-12 (§13 D4) |
| character range | `0x20`–`0x7E` (since the token rule, implied stronger; retained as the outer bound) |
| length | **exactly 215 bytes**, host and device, over the NORMALISED string |
| word count | `2 ≤ N ≤ 24` for the generated mode |
| checksum | never required, at any length (§8b) |

215 is `LongestWord × 24 + 23`, and `bip39.LongestWord` is a declared constant
equal to 8. `passphrase.MaxLen = 100` does **not** apply: its own comment calls
it "a plate-capacity limit chosen for legibility", a fact about steel rather
than about entry.

**The token rule was added 2026-08-12, by operator ruling.** The device only
ever grew a word keyboard, so an ASCII passphrase — legal under decision 8 as
written — sealed a payload the machine it was for could never open. `me` now
refuses at `pack`, naming the offending token (one wrong word in twelve is
useless to hunt otherwise), and the check runs AFTER normalisation, so case
never causes a refusal. It is deliberately NOT the `[cliff]` predicate: that is
a word COUNT (§12.1) and this is only its wordlist half. What did NOT change:
two words are still legal, still below `[cliff]`, and still only warn (F2).
**Also enforced as of the same date: the 215-byte cap** — both bounds had been
declared on both sides and enforced on neither, which the journeys review found
and measurement confirmed. Payloads sealed with an ASCII passphrase before that
date remain unopenable on the device; the narrowing is at creation, so nothing
recreates them.

### 12.6 `[mdmk-decode]`

**A `ClassMDMK` record is DECODE-CONFIRMED when the payload's own `ClassMDMK`
records contain the complete card set it belongs to, and that set reassembles
and decodes by the format's real decoder** — semantics-bound, per the
Rust-primary rule: the `md`/`mk` decoders `decode_public_set` already drives in
the primary Rust crate; `md.Reassemble` and its `mk` sibling in the Go port.
**Any other outcome — an incomplete set, a reassembly failure, a decode failure
— leaves the record UNCONFIRMED, and for flag evaluation (§3.3.3) an
unconfirmed record counts as SECRET.** Nothing is refused: admission (§3.3.2)
and consumption are untouched.

The set a record belongs to is found by runs (§14d): a record joins the latest
group of its (hrp, chunk-set id) that holds fewer strings than the count its first string states; otherwise it
opens a new group.

Added 2026-08-12, demoting §5.3.2's refusal — §13 D6 records what it was and
what the change cost. Host and device compute it identically for the reason
`[cliff]` is a pure function: it depends only on the record bytes, never on a
header field an attacker could flip.

## 13. What was demoted, and why — operator rulings 2026-08-11 and 2026-08-12

**"We don't care much about security for this feature, only look for things that
block workflow."** Combined with the earlier ruling that this is "the unsafe
branch to begin with and only modest effort is put in to ensuring safety."

This section exists so a later reader sees **decisions, not drift**. Each row
was a deliberate security mechanism; each was demoted because its only visible
effect was to stop an operator doing something.

| # | was | is now | what it cost |
| --- | --- | --- | --- |
| D1 | `[compared]` set only by a `[cliff]`-above AEAD open | set by **any** successful open | `me sysw pack --passphrase-ask` over secret-only records produced a payload **no device could ever consume**, with `me` exiting 0 and warning nothing (R0 round 5 A) |
| D2 | flag F5 + test 23: refuse the unconsumable payload | **deleted** | the state D1 created no longer exists, so the flag that named it has nothing to name |
| D3 | `me` **refuses** sub-threshold passphrases over secret content without `--allow-weak` | **prints a warning and proceeds** | a refusal at creation for a property the operator has declassified. *This reverses an operator ruling of the same day, on the operator's instruction* |

**Four more rows, 2026-08-12 — three operator rulings folded from the journeys
review (`design/agent-reports/journeys-fable-specplan-review.md`), and one
ruled at the fold itself and marked so.** D4 runs the OPPOSITE direction from
every other row in this section: it ADDS a refusal. It earns its place because
what it buys is the one thing this section refuses to trade away — an artifact
that can actually be consumed.

| # | was | is now | what it cost |
| --- | --- | --- | --- |
| D4 (2026-08-12) | decision 8: a user-supplied passphrase may be any printable ASCII | every token must be a BIP-39 English word, checked after normalisation; `me` refuses at `pack`, naming the token — `[passphrase-bounds]` (§12.5) | the free-text mode itself. The device only ever grew a word keyboard, so an ASCII passphrase sealed a payload the machine it was for could never open — the R0-C4 shape, live in shipped code (review J-B′). Narrowing the host was chosen over building §8a's keyboard, which is superseded with it. Unchanged: two words legal, below `[cliff]`, warn-only (F2). Pre-D4 ASCII-sealed payloads stay unopenable on the device |
| D5 (2026-08-12) | §5.5: after a payload-sourced engrave the device reminds the operator to overwrite the region (test 13); §3.2: EVERY screen that consumes a record names its source | reminder withdrawn, test 13 `Dropped`; §3.2 scoped to the screen where the record enters the program | no provenance survives `take()`, so both required reshaping the session to carry provenance through the engrave pipeline, and the operator judged neither worth it. Erasure stays operator-initiated and is now unprompted: `me sysw wipe`, and §5.3.2's erase item |
| D6 (2026-08-12) | §5.3.2: a `ClassMDMK` record that does not reassemble-and-decode is REFUSED | `[mdmk-decode]` (§12.6): an unconfirmed record counts as secret for flags, and loads anyway | the refusal — which was never implemented, and transcribed verbatim would have refused the single-card payloads `bundleFlow` legitimately seeds with: a workflow block for a security property, the exact class D1–D3 removed. New cost, accepted: an innocent partial card set now warns |
| D7 (2026-08-12, ruled at fold) | §3.3.2a: ONE admission function on every path | the §3.3.2 table is the normative oracle; enforcement is per-site — each consumption site hard-codes its one admitted class, and a structural test reconciles every site against the table (plan stage 13) | the run-time funnel. `admits()` had zero production callers when this was ruled (one since 2026-08-25: `gui/sysw_unload.go:89`, the Transaction cycle — §3.3.2's dated note), and wired in it could never return false at any existing site — a check that cannot fail — while a wrong future site could omit the call. The RULE (admission is class-only, source-blind) is untouched |
| D8 (2026-08-12) | decision 1 freezes `seal/` outright | **VISIBILITY-ONLY changes are carved out**: an item may be widened (e.g. `fn` → `pub(crate) fn`) when `sysw` needs the same rule, provided the body, the signature and the emitted bytes are untouched | `sysw` was keeping a hand-copy of `seal::record::chunk_key`, and two implementations of one rule is the shape that already cost this module a silently dropped secret record. The freeze exists to stop Sealed Payload's BEHAVIOUR drifting; a visibility keyword cannot move behaviour, and the vectors are byte-identical across the change. **Not a general unfreeze** — anything touching a body, a signature or an output still requires a fresh ruling |
| D9 (2026-08-12) | §3.1's source picker precedes EVERY seed entry | it is offered only when a choice actually exists — a loaded payload or a tag source. With neither, entry goes straight to typing | the picker landed on the most-walked path in four programs and cost a click to offer one option. The payload load stays automatic at boot and dismissible, which is where the operator meets it |
| D10 (2026-08-12) | §5.5 / §5.3.2: the device offers to ERASE the payload region | **the firmware never writes flash.** The operator may UNLOAD a payload — the session is cleared, flash is untouched — and the word *erase* is not used on the device | erasing implies the bytes are gone, and they are not. Overwriting the region stays a HOST operation (`me sysw wipe`). This also removes the only flash-write path the tree would have had, so no XIP-safety question and no destructive-write risk class arises at all |
| D11 (2026-08-12) | §3.2: every screen consuming a payload record names its source | the OFFER screen naming the source satisfies it where the operator picks — Engrave Text and BIP-39 Password render a separate F3 acceptance screen; the `syswOffer` sites do not, and need not | consistent with §3.2 as D5 already scoped it to the entry screen. Recorded so the asymmetry is a reading, not an oversight |
| D12 (2026-08-12) | §7's every-word verify inherits the seed keyboard's checksum gate | **`checksumGate` is OFF for §7 verification** | a checksum-masked keyboard hides a wrong LAST word, which is exactly the defect a mis-cut plate produces and §7 exists to hunt. The implementer's reasoning beat the plan's; absorbed here so it is not re-litigated |
| D13 (2026-08-12) | §12.2 `[compared]`: declining the digest comparison leaves the payload loaded-but-unconfirmed, and `take()` refuses it later | **declining UNLOADS it immediately.** `ctx.sysw = nil`, and the operator is told "Not Loaded — Digest not compared. Nothing was loaded." | operator ruling. A payload the machine holds but will not use is a state with no operator meaning: every later screen has to explain why the source it can see is refused. Unloading collapses that to one honest outcome at the moment the operator makes the decision. It costs nothing — the payload is still in flash and the loader can be re-entered — because per D10 the firmware never writes flash. **Implemented in fork `0d2801c`; CONFIRMED ON THE MACHINE 2026-08-13 at `v0.0.0-g20e99a6`** |
| D14 (2026-11-22, S1) | an mr1 string is `ClassUnknown` and `me sysw pack` refuses it as unrecognised (F-699) | `ClassMr` (§14b); **a broken, incomplete, with a chunk repeated inside one copy, split or mixed mr1 card is REFUSED** at `pack` (exit 2) and at the kit door, never flagged | like D4 it ADDS refusals, against this section's direction, and earns them the same way: an mr1 record has one consumer, the kit door, whose product is a recovery card on steel. A partial card there is a backup that cannot be read, and no legitimate payload carries one (unlike D6's single md1 card of a set, which `bundleFlow` seeds with). The load itself still refuses nothing (§14e). Basis: Brian 2026-11-22, Q6 (kit door in Engrave Bundle) and "rest per synthesis" (the synthesis's mr1 refusal list and chunk-set rule) |

**What was NOT demoted**, because none of it refuses anything: F2 still warns
that a payload was weakly protected; F1 still warns that a secret sits
unencrypted in flash; §6.2.2a still records that residue is accepted; §6.2.2's
no-regrow buffer is an implementation constraint, not a gate.

**And nothing in the workflow-blocking class was touched.** Payloads that cannot
be opened, passphrases that cannot be typed, host/device disagreements that make
an artefact unusable, and §2.2 item 8's obstacle table are the defects every R0
round from 1 to 5 actually found, and they remain blocking. The demotions above
are the opposite class: mechanisms that worked exactly as designed and were not
worth what they cost.

## 14. mr1 records, the kit door and the Refugium warning — amendment S1, 2026-11-22

Goal 2 (Brian 2026-11-22): the SeedHammer engraves a whole Refugium backup kit
from a payload, with no retyping. Secrets do not travel here: they ride the
extended Sealed Payload (MNEMBLOB v2, `SPEC_encrypted_payload_delivery.md`,
amendment S1b). This section carries the PUBLIC part of a kit (mr1 cards, mk1
plates and the optional md1 card) in this container, and adds one warning for a
secret that arrives here anyway. Who writes the kit payload (`mr-sitting`, spec
S3) and what mr-gui shows (spec S4) are not decided here; what they must agree
with is: the string, set and kit rules (§14b to §14d), the sentences (§14g)
and the vectors (§14i).

### 14a. The rulings this section rests on

Each line: the ruling, then the spec text it touches.

- Q6 (Brian 2026-11-22): a kit door in Engrave Bundle, no new carousel
  program in v1. §3.3.2 gains the `Mr` column at Engrave Bundle only; §14e.
- Q4: public strings unsealed by default, sealed allowed. No spec text
  changes: the kit door reads a loaded session, and both variants load one.
- Q3: the Refugium build WARNS on a loaded payload holding a secret, plaintext or
  sealed (STOP-2, RULED (a): Brian 2026-11-22), and does not refuse it. Decision 6 is unchanged; §3.3.3 and §14f add the
  warning line.
- Q7: one card copy per kit that holds it. A payload may carry a card more
  than once (S4: one copy per kit that holds it); each copy is its own card k.
  Starting the run at a card again also cuts a further copy (§14c, §14e).
- Q9: public plates grouped by kit, after the seed plates. The payload's
  record order is the producer's order; the device keeps it and never sorts.
- Q10: public plates packed text-only. The kit door offers TEXT ONLY.
- Q16: numbers-only marks on public plates. §14e marks; the literal text is
  STOP-3 (RULED 2026-11-22, §14j), because the recommended "Card k/N · Plate p/q" cannot be engraved
  as written.
- Round 2 (Brian 2026-11-22): mr1 and mk1 stay out of the Sealed Payload in
  v1. No spec text changes: the Sealed Payload row of §3.3.2 stays dashes.
- "Rest per synthesis": the synthesis's mr1 refusal list (upper or mixed case,
  incomplete set, duplicate index), its chunk-set rule (complete, contiguous,
  chunk-set id recomputed, no duplicate) and its boot routing ("Engrave kit now
  (N cards, M plates)"). §14b to §14e, and §13 D14 for the refusals.

F-699 asked for the mr1 validator to be injected into the library so that
`mnemonic_engrave` takes no `mr-codec` dependency. This section meets the same
end differently: the string and framing rules are a BCH residue, a 38-bit
header and one SHA-256, so the library implements them itself (as it does for
mt1) and needs neither `mr-codec` nor an injected validator. That is a code
choice, recorded so the F-699 entry can be closed against it.

### 14b. `ClassMr`: the string rule — NORMATIVE, Rust first

An **mr1 candidate** is a record whose trimmed form (the trim every
constellation arm of `classify` applies, §5.3.1's order) begins with `mr1` in
any case. A candidate is `ClassMr` when it passes every check below, run in
this order; otherwise it is `ClassUnknown`, and the first check it fails is its
reason. `L` is the number of characters after `mr1`.

| order | reason | the check fails when |
| --- | --- | --- |
| 1 | `MR_CASE` | the record holds any ASCII capital letter (all upper and mixed case alike) |
| 2 | `MR_CHARACTER` | a character after `mr1` is not in `qpzry9x8gf2tvdw0s3jn54khce6mua7l` |
| 3 | `MR_LENGTH` | `L` is under 14 or over 93 (the whole record under 17 or over 96 characters) |
| 4 | `MR_CHECKSUM` | BIP 93's `ms32_polymod`, from init `0x23181b3`, over `hrp_expand("mr")` and the `L` symbols, is not `0x085d21404aee15059` |
| 5 | `MR_VERSION` | the first symbol after `mr1` is the card's version and is not 1 (`p`) |
| 6 | `MR_CHUNK_SHORT` | the chunk flag is set (a chunk) and it has fewer than 8 symbols before its 13-symbol checksum |
| 7 | `MR_CHUNK_PADDING` | the chunk flag is set and the bits after its 38-bit header are not whole bytes followed by 0 to 4 zero bits |

What the rule rests on: mnemonic-refugium `design/SPEC_refugium_mr1.md` §3,
"String layer and checksum" and "Chunked form", and `crates/mr-codec/src/bch.rs`
(the length is counted over the symbols after `mr1`, as md1 counts it, not by
BIP 93's expanded rule). `MR_CHECKSUM` is exact validity: no correction is ever
applied, for §5.3.1's reason (a record is engraved verbatim).

Two departures from `mr`, both deliberate. **Upper case is refused**, where mr
reads an all-upper card: a payload is not a keyboard, the device engraves the
record verbatim, and the kit's strings are the lowercase ones mr prints, so an
upper-case record is a string that was retyped or converted on the way. And
**the record is not stripped of spaces or hyphens**, where mr strips them:
§5.3.1's canonical unbroken form binds every record.

`ClassMr` is **not secret and not bearer** (§3.3.1): it may sit on argv, it
raises no F1, F2 or F4, and it has no confirmation walk (§11, STOP-1). The
classify arm sits directly after the mt1 arm in both implementations; no
earlier arm can match an mr1 string, so no record changes class.

The **chunk flag** is the first bit after the 5-bit version. A string whose
chunk flag is clear is a **single-string card**; a string whose chunk flag is
set is a **chunk**, and its 38-bit header reads, MSB first: version (5 bits);
chunk flag (1 bit); chunk-set id (20 bits); count − 1 (6 bits); index (6
bits). The bytes after the header are the chunk's **slice**.

### 14c. The mr1 chunk-set rule — NORMATIVE

The rule runs over every `ClassMr` chunk of a payload, after every candidate
has passed §14b. Chunks are grouped into **sets** in payload order: a
chunk joins the latest set with its chunk-set id when that set holds fewer
chunks than its first chunk's count; otherwise it opens a new set. Two sets with one chunk-set id are two copies of a card, each
its own card in the kit list (S4 E6-14 item 2). Sets are taken in the order of
their first record in the payload, and the first set that breaks a rule is
refused with that rule, checked in this order:

| order | reason | the set breaks the rule when |
| --- | --- | --- |
| 1 | `SET_COUNT` | a chunk's count differs from the count of the set's first record (in payload order) |
| 2 | `SET_INDEX` | a chunk's index is not below that count |
| 3 | `SET_DUPLICATE` | an index occurs twice, whether or not the two strings are the same |
| 4 | `SET_MISSING` | an index from 0 to count − 1 is absent |
| 5 | `SET_SLICES` | with the slices in index order and `len` their total length: `len` is under 2, or count is not max(2, ⌈len / 45⌉), or a slice is not ⌈len / count⌉ bytes (the last: the rest) |
| 6 | `MR_VERSION` | the first 5 bits of the joined content are not the version on the strings |
| 7 | `SET_ID` | the top 20 bits of SHA-256(`"mr1/chunks"` ‖ the slices in index order) are not the set's chunk-set id |
| 8 | `CARD_SPLIT` | a record that is not in the set sits between the set's first and last record |

The order of chunks **inside** a set is free: a set given as chunk 1 then
chunk 0 passes. Each detail a sentence names (§14g) is fixed here: for
`SET_COUNT` and `SET_INDEX`, the first record in payload order that breaks the
rule; for `SET_DUPLICATE`, the first repeated index in payload order and the
first two records that carry it; for `SET_MISSING`, the lowest absent index;
for `MR_VERSION`, the set's first record in payload order;
for `CARD_SPLIT`, the first such record.

A single-string card has no set and passes this rule. Two different cards
whose chunks are mixed are two sets, each short of chunks, and the first is
refused `SET_MISSING` (vector `mixed-cards`).

**Not checked, on purpose: whether the reassembled bytes are a card** (seat
map, shapes, network). The rules above are mr's framing rules (mr1 spec §3,
"Decode (D)", its order kept); decoding the card is mr-codec's and is STOP-1.

### 14d. The kit rule and admission — NORMATIVE

A payload **offers a kit** when it holds at least one mr1 candidate (§14b).
A payload with no mr1 candidate offers none, and Engrave Bundle and the
payload menu behave exactly as before this section.

A payload that offers a kit is **eligible** when every check below passes,
run in this order over all its records (public section, then secret section);
the first failure is its reason:

| order | reason | fails when |
| --- | --- | --- |
| 1 | the §14b reasons | an mr1 candidate, in payload order, is `ClassUnknown` |
| 2 | `KIT_OTHER_RECORD` | a record, in payload order, is neither `ClassMDMK` nor `ClassMr` |
| 3 | the §14c reasons | an mr1 set breaks §14c |
| 4 | `KIT_UNCONFIRMED_MDMK` | a `ClassMDMK` record, in payload order, is unconfirmed under `[mdmk-decode]` (§12.6) |
| 5 | `CARD_SPLIT` | an md1 or mk1 card (one `[mdmk-decode]` group; a single-string md1 is a card alone) has a record of another card between its first and last record |

`[mdmk-decode]` (§12.6) groups md1/mk1 records, in every payload, by the same run rule
(a record joins the latest group of its (hrp, chunk-set id) while that group holds fewer
strings than the count its first string states), on host and device alike, so two complete copies of one mk1
card each confirm; F1, F2 and F4 read the same grouping.

An eligible kit is a list of **cards** in the order of their first record: an
mr1 card (a single string or one set), an mk1 card or an md1 card. Each card
has: its **kind** (`md1`, `mk1` or `mr1`); its strings in index order (a single
string is index 0); **begins**, the first 8 characters of its index-0 string;
**ends**, the last 4 characters of its highest-index string. N is the number of
cards.

**Admission (§3.3.2).** `ClassMr` is admitted at Engrave Bundle and nowhere
else, and Engrave Bundle consumes it only through the kit door: the gather
flow, which takes md1 and mk1 cards, never offers an mr1 record. The kit door
consumes the kit's `ClassMDMK` records too, under Engrave Bundle's existing
`MDMK` cell. The Sealed Payload container is untouched: `seal`'s allow-list
still refuses an mr1 record, and `me seal` still answers "unrecognized HRP
'mr'".

### 14e. The device: boot routing, Engrave Bundle and the kit door

Both builds carry this; nothing here is profile-gated. Every text in quotes is
NORMATIVE and is listed again in §14g where it has a substitution.

**The plate plan.** A card's strings, in index order, are packed onto plates
by the fork's existing first-fit packer (`bundlePlatePlan`,
`bundleCardPlates`), never across cards. That packer already trial-fits every
plate against a worst-case title AND footer of 18 of the font's widest glyph
(`bundlePlateFitMark`, `backup.MaxTitleLen`), so marking a plate changes no
plate count. Plate p of q of card k of N carries the title "CARD k/N" and the
footer "PLATE p/q" (STOP-3, RULED 2026-11-22). M is the total number of plates of the N cards.

**The payload menu (Load Payload, and at boot).** After a payload loads (the
digest was compared, §12.2), when the payload offers a kit:

- eligible: the menu's lead is "Engrave kit now (N cards, M plates)?" and its
  choices are ENGRAVE KIT, LOAD AGAIN, UNLOAD, in that order. ENGRAVE KIT
  opens the kit list. A card or plate count of 1 is written "1 card" or
  "1 plate";
- not eligible: before the menu, a screen titled "Kit Refused" shows the
  reason's sentence (§14g), a blank line, and "Nothing from this payload
  can be engraved as a kit. Write the kit payload again." Its only way on is
  to dismiss it; then the menu shows exactly as it does today.

The payload menu opens after every load of a payload that offers a kit,
whatever started the load: at boot, from the Load Payload carousel entry with
nothing loaded, and by LOAD AGAIN. Both bullets apply every time the payload
menu opens while this payload is loaded, after a load and from the carousel,
so "Kit Refused" shows once at each load and then the menu. At a load, "Kit
Refused" comes after the Payload Warnings screen and its KEEP / UNLOAD, and is
not shown when the holder chose UNLOAD; a load that ends in UNLOAD opens no
menu. A payload that offers no kit is unchanged (§14d): the menu follows its
load at boot only, and a load of it from the carousel or by LOAD AGAIN returns
to the carousel.

The menu already opens at boot after a load (G-P3.15), so this is the boot
route: a kit payload is one press from the kit list. A payload that offers no
kit shows today's menu unchanged.

**Engrave Bundle.** With a loaded payload that offers a kit: eligible opens
the kit list at once (no gather, no "Cards from where?"); not eligible shows
the "Kit Refused" screen above and then returns to the carousel. With no
payload, or a payload that offers no kit, Engrave Bundle is unchanged.

**The kit list**, titled "Engrave Kit": a paged, selectable list (the unlock
plate list's pattern: Back, Page, OK). Its first line is "N cards, M plates.
Start at:" (with "1 card" and "1 plate" as in the menu) and each entry reads "Card k of N: <kind>, begins <begins>, ends
<ends>", with " (cut)" appended when every plate of that card has been cut
since this payload was loaded. The highlight opens on card 1 when the list is
entered from the menu or from Engrave Bundle and after a run reaches the end of
the kit; after a run stops by Back, it opens on the card the run stopped in;
after a plate does not fit, it opens on that plate's card.
OK starts the run at the highlighted card; Back returns to the carousel.

**The run** cuts the cards from the chosen card k to card N, in list order.
For each plate, a choice screen titled "Card k of N | Plate p of q", lead
"Choose engraving", offers one choice, TEXT ONLY; choosing it opens the
engrave screen. An engrave that does not complete shows the same choice
screen again. Back on the choice screen:

- before the card's plate 1 is cut (p = 1): returns to the kit list, with no
  other screen;
- after (p > 1): a screen titled "Engrave Kit" says "Stopped before plate p of
  q of card k of N. To finish this card, choose card k in the list again: it
  starts again at its plate 1." and then returns to the kit list.

After the last plate of card N, a screen titled "Engrave Kit" says "Cards s to
N of this kit are cut.", s being the card the run started at ("Card N of this
kit is cut." when s = N), then the kit list returns. The ms1 reminder that ends Engrave Bundle's gather flow is not
shown: a kit's seeds come through the Sealed Payload. A plate that does not lay
out (which the shared geometry should make impossible) shows a screen titled
"Engrave Kit" saying "Card k of N, plate p of q does not fit on a plate, so
this kit cannot be engraved on this machine." and returns to the kit list.

Nothing is written to flash and nothing survives a power cut: the " (cut)"
marks live in the session, and mr-gui's ticks (S4) are the record of progress.
A payload may carry a card more than once (S4: one copy per kit that holds
it); each copy is its own card k. Starting the run at a card again also cuts a
further copy (Q7).

### 14f. The Refugium warning

In the Refugium build, when a loaded payload, plaintext or sealed (STOP-2,
RULED (a): Brian 2026-11-22), holds a record whose class is secret by §3.3.1
(`ClassMnemonic`, `ClassCodex32Secret`, `ClassPassphrase`, `ClassPreimage`,
`ClassPhrase`), the "Payload Warnings" screen shows the line below: in a
plaintext payload directly after the line "A SECRET is stored unencrypted in
flash."; in a sealed payload as the screen's last line, after F2's line when F2
is raised, and the screen shows for this line alone when no flag is raised.
The line:

"Refugium build: secrets travel only in the Sealed Payload, never in this one.
Unload this payload unless you mean to engrave its secret now."

The KEEP / UNLOAD choice follows the screen whenever this line is on it, and
nothing is refused (Q3). An md1/mk1 record that is secret only because it is unconfirmed
(`[mdmk-decode]`) does not raise this line; its own F1 line is unchanged. The
default build never shows it.
(`ClassPassphrase` cannot reach this screen in the Refugium build, whose load
refuses a `pass:` record first; it is listed so the rule reads off §3.3.1.)

### 14g. The sentences — NORMATIVE

One sentence per reason, on both surfaces. The placeholders differ by surface:

| placeholder | `me` (stderr) | the device |
| --- | --- | --- |
| `{R}` (opens a sentence) | `record <i>, as given (records count from 0)` | `Record <n> of this payload` |
| `{r}` (inside a sentence) | `record <i>, as given (records count from 0)` | `record <n> of this payload` |
| `{rr}` | `records <i1> and <i2>, as given (records count from 0)` | `records <n1> and <n2> of this payload` |

`<i>` is the position in the list given to `me sysw pack`, from 0; `<n>` is
the position in the loaded payload, from 1, public section first (the device's
existing count, `syswFirstPassphraseRecord`). `{B}` is the first 8 characters
of the set's or card's first record in payload order; `{k}` is the card's kind;
`{n}` is the record's length in characters;
`{class}` is the surface's existing name for the record's class (`me`'s
`class_name`, the device's inventory name). The counts are as §14c fixes them:
`{c}` and `{c0}` the counts, `{cm1}` the count less one, `{i}` the index.

| reason | sentence |
| --- | --- |
| `MR_CASE` | {R} is an mr1 string with capital letters; the mr1 strings of a kit are all lowercase, as mr prints them. |
| `MR_CHARACTER` | {R} begins mr1 but holds a character no mr1 string uses. |
| `MR_LENGTH` | {R} begins mr1 but is {n} characters long; an mr1 string is 17 to 96 characters long. |
| `MR_CHECKSUM` | {R} is an mr1 string whose checksum does not match: at least one character is wrong. |
| `MR_VERSION` | {R}: mr1 version {v} is not one this release reads (it reads 1) |
| `MR_CHUNK_SHORT` | {R} is an mr1 chunk too short to hold its chunk header. |
| `MR_CHUNK_PADDING` | {R} is an mr1 chunk that does not end the way mr ends a chunk (0 to 4 zero bits after its last byte). |
| `SET_COUNT` | The mr1 card that begins {B} disagrees with itself: {r} says the card has {c} chunks, but its first chunk says {c0}. |
| `SET_INDEX` | The mr1 card that begins {B} has {c} chunks, numbered 0 to {cm1}, but {r} is numbered {i}. |
| `SET_DUPLICATE` | The mr1 card that begins {B} holds chunk {i} twice: {rr}. Each copy of a card holds each chunk once, and a copy must be complete before the next copy starts. |
| `SET_MISSING` | The mr1 card that begins {B} is incomplete: chunk {i} of its {c} chunks is missing (chunks are numbered from 0), or a chunk repeated after a complete copy began a second, incomplete copy. |
| `SET_SLICES` | The mr1 card that begins {B} is not divided into chunks the way mr divides a card, so mr did not write it. |
| `SET_ID` | The mr1 card that begins {B} does not match its own chunk-set id: its chunks come from different cards, or one was altered. |
| `CARD_SPLIT` | The {k} card that begins {B} is split: {r} sits between its strings but is not part of it. Keep each card's strings together. |
| `KIT_OTHER_RECORD` | {R} is not an md1, mk1 or mr1 string (it is: {class}), so this payload is not a kit. |
| `MR_MANY_SETS` | too many different strings have the set id {id} to check them: give the strings of one card at a time |
| `KIT_UNCONFIRMED_MDMK` | {R} is an md1 or mk1 string whose card does not decode: it is incomplete or damaged. |

`{id}` is the set id in five lower-case hexadecimal digits. For
`KIT_UNCONFIRMED_MDMK` the table gives the fallback when there is no
specific fault. A many-sets or whole-list fault is shown verbatim, without
a record number. Other faults read `{R}: {fault}`.

`{v}` is the version, as a number. When the strings of a set say version 1 and their content says another, the sentence is: {R}: mr1: the strings say version 1 and their content says version {v}

Every screen text of §14e and §14f is in quotes there; none has a
placeholder other than the counts and positions named beside it.

### 14h. The `me` surface

- `me` runs §14b to §14d over the records in **payload order**: the public
  section, then the secret section, each in the order given (the order `me
  sysw show` lists them), so its verdicts and details are the device's; `{r}`
  and `{rr}` then name each record by its as-given index.
- `classify`: the `ClassMr` arm of §14b; an mr1 candidate that fails it is
  `Unknown` with its §14b reason, never `Unrecognised`. `class_name` names
  the class "mr1 string"; `me sysw show` prints "public record <i>: mr1
  string" for one.
- `me sysw pack`: an mr1 candidate refused by §14b prints "me: " and its
  sentence and exits 2 (the existing unclassifiable path). Then the §14c rule
  runs over the payload; a refusal prints "me: " and its sentence and exits 2.
  Then, when the payload holds a `ClassMr` record, the kit rule's checks 2, 4
  and 5 run; a failure prints "me: this payload is not a kit the device will
  engrave: " followed by its sentence, once, on stderr, and the pack goes on
  (exit 0). An `mr1` CARD_SPLIT is a §14c refusal; an md1/mk1 CARD_SPLIT is
  this warning.
- `MR_VERSION`, of a string or of a set, and the faults of `md1`, `mk1` and
  `mt1` cards that SPEC_versioning_v0_1 R49 names, are checked before the
  above: `me sysw pack`, `me seal`, `me hash`, `me ndef` and `me bundle` print
  "me: " and the sentence (`ndef` and `bundle` without the record part), exit 2
  and write nothing. `me ndef` does so for one string; it refuses a list by its
  own earlier text.
- When the strings with one set id make more than 256 sets they are not read,
  and `pack`, `seal`, `hash` and `bundle` refuse with "too many different
  strings have the set id <hhhhh> to check them: give the strings of one card at
  a time", exit 2, nothing written.
- The `Unrecognised` refusal and `pack`'s help name the new string:
  "not an md1/mk1/mr1/ms1/mt1 string" and "an md1/mk1/mr1/ms1/mt1 string".
- No flag is added or changed. `me seal`, `me hash`, `me ndef` and `me bundle`
  change only as the two bullets on R49 above say.

### 14i. Vectors, tests and build impact

**Vectors.** `design/vectors/sysw_mr_v1_vectors.json`, written by
`scripts/gen-sysw-mr-vectors.py` (an independent Python implementation of
§14b and §14c, self-tested on twelve real mr1 strings in four sets) and
checked by `scripts/check-sysw-mr-vectors.sh`, which runs `mr decode` on every
string and set vector as the format's oracle and `me sysw show` on every kit
vector's md1/mk1 strings. The cards are signet cards from `mr create
--network signet` over BIP-39 test-vector seeds; the constructed vectors carry
their construction in `why`. Counts: 13 string, 12 set and 10 kit vectors.

| vector | outcome |
| --- | --- |
| `single-card`, `chunk-0`, `chunk-1` | `ClassMr` |
| `upper`, `mixed` | `MR_CASE` (mr reads `upper`) |
| `character-b` | `MR_CHARACTER` |
| `too-long`, `too-short` | `MR_LENGTH` |
| `checksum` | `MR_CHECKSUM` |
| `reserved-u` | `MR_VERSION` |
| `chunk-short` | `MR_CHUNK_SHORT` |
| `chunk-pad-long`, `chunk-pad-nonzero` | `MR_CHUNK_PADDING` |
| `complete`, `complete-reversed`, `framing-only` | pass (`framing-only` is not a card: mr refuses it, STOP-1) |
| `missing`, `mixed-cards` | `SET_MISSING` |
| `duplicate` | `SET_DUPLICATE` |
| `count` | `SET_COUNT` |
| `index` | `SET_INDEX` |
| `id` | `SET_ID` |
| `slices`, `count-formula` | `SET_SLICES` |
| `split` | `CARD_SPLIT` (mr1) |
| `kit-2of3` | eligible: 6 cards (mr1, four mk1, md1) |
| `kit-two-copies` | eligible: 4 cards (mr1, mk1, the same mr1 again, a second mk1) |
| `kit-two-copies-mk1` | eligible: 4 cards (mr1, mk1, the same mr1 again, the same mk1 again) |
| `kit-single` | eligible: 1 card |
| `kit-text` | `KIT_OTHER_RECORD` (free text) |
| `kit-mk1-alone` | `KIT_UNCONFIRMED_MDMK` |
| `kit-mk1-split` | `CARD_SPLIT` (mk1) |
| `kit-upper` | `MR_CASE` |
| `kit-missing` | `SET_MISSING` |
| `no-mr1` | offers no kit |

**Tests.** §8.3 tests 24 to 32.

**Build impact (the tests and files that change).**

- me: `crates/me-cli/src/sysw/record.rs` gains `Class::Mr` (not secret, not
  bearer); a new `sysw/mr.rs` holds §14b to §14d and loads the vector file;
  `sysw/mod.rs` gains the classify arm and the `UnknownReason` for §14b;
  `main.rs` gains the sentences, the pack steps of §14h, `class_name` and the
  `show` line; `sysw/coverage.rs` places tests 24 to 32 and its `HIGHEST`
  becomes 32.
- me tests that pin changed text: `crates/me-cli/tests/sysw_cli.rs` (the
  `Unrecognised` sentence, 2539 and 2559) and any test that packs an mr1 string
  and expects exit 2 with `Unrecognised`.
- Fork (Go port, after the Rust): `codex32` gains the mr1 verifier;
  `sysw/classify.go`, `sysw/record.go` gain `ClassMr`; the §14c and §14d
  rules port with the vector file vendored; `gui/sysw_admit.go` gains the
  `progBundle` cell and `gui/sysw_admit_oracle_test.go` changes with it;
  `gui/sysw_unload.go` (the menu), `gui/bundle_flow.go` (the door, the plan
  with marks), `gui/sysw_load.go` (the §14f line, as a `_refugium.go` /
  `!refugium` twin per `gui/refugium_build_test.go`), `gui/transaction.go`
  (`txClassName` names `ClassMr` "mr1 string"). The comment above the boot
  load in `gui/gui.go` that calls the Sealed Payload frozen is S1b's.
- me and Go, the run grouping (§14c, §14d): me's `mdmk_unconfirmed_why`
  (the `[mdmk-decode]` caller of §14d check 4 and of F1, F2, F4) and the Go
  `md.Reassemble` caller group md1/mk1 records by runs, not by (hrp, chunk-set
  id) alone. RED row, which fails today (all four records "md1/mk1 —
  unconfirmed", "the device will treat it as a SECRET"): `me sysw pack
  --no-passphrase --in dupmk.txt --out dupmk.bin; me sysw show dupmk.bin`,
  where `dupmk.txt` is the two strings of the first mk1 plate (`kit-two-copies-mk1`)
  given twice; `scripts/check-sysw-mr-vectors.sh` prints it as `RED
  kit-two-copies-mk1` until the build flips that arm.
- Toolkit manual: `docs/manual/src/30-workflows/3B-payload-unlock-refusals.md`
  "Which records get refused" (the Sealed Payload's unlock refusal, which
  still refuses an mr1 record, §14d) gains one row for an mr1 string naming
  where it belongs (a `sysw` payload), in lockstep with the me build. The §14g
  sentences are not transcribed there: `me` prints its own (§14h), and the
  device's "Kit Refused" screen is not on that page.
- mr (S3) and mr-gui (S4): the kit payload writer must satisfy §14c and
  §14d, and mr-gui's rows use the kit list's card order and its begins/ends.

### 14j. STOPs — product questions, all ruled 2026-11-22

- **STOP-1. Does any implementation decode an mr1 card before engraving it?**
  RULED (a), Brian 2026-11-22.
  (a) No, framing only, everywhere (the text above), with §11's non-claim:
  a writer other than mr can hide up to 50 bytes per string, unflagged.
  (b) `me sysw pack` also decodes each card with mr-codec (the F-699 injected
  validator, behind me's `mr1-cli` feature) and refuses a set that is not a
  card; the device stays framing-only. (c) Both decode. **Recommended: (a)**:
  the kit payload's only v1 writer is mr's own code, the device cannot decode a
  card without porting mr-codec's card layer, and (b) helps only kits packed by
  hand with me built with that feature.
- **STOP-2. Does the §14f line also appear for a SEALED systemwide payload
  holding a secret, in the Refugium build?** RULED (a), Brian 2026-11-22. Q3 named the plaintext case. (a)
  Yes, the same line, since the Refugium rule is about the container that
  carries secrets, not about encryption; (b) no, plaintext only. **Recommended: (a).**
- **STOP-3. The engraved marks.** RULED (a), 2026-11-22 (decided by the
  coordinator, to WORDING_REVIEW). The recommended "Card k/N · Plate p/q"
  cannot be cut as written: "·" is not in the engraving font (only printable
  ASCII is, `font/sh/sh_coverage_test.go`), and the packer reserves 18
  characters per mark row (`bundlePlateFitMark`), so "CARD 12/14 PLATE 1/2"
  (20) may not fit. (a) Title "CARD k/N", footer "PLATE p/q" (the text above;
  two rows of each plate). (b) One footer "k/N p/q". (c) One footer
  "CARD k/N PLATE p/q", shortened to "C k/N P p/q" when over 18 characters.
  **Recommended: (a)**, the only form that reads the same on every plate.

### 14k. The secret list

This section closes no row of `coordinator/status/secret-criticals.md` and
keeps every kit row open: `kitarch-a-s1`, `kitarch-b-s1` and `kitarch-c-a1`
stay on the alpha list by Brian's Q3 ruling (§14f warns; nothing refuses);
`kitarch-a-s2`, `kitarch-b-s2`, `kitarch-c-a2` and `kitsynth-s1` concern
secrets in this container, which the kit path no longer routes here (S1b);
`kitarch-c-a3` and the `kitsealx-*` rows belong to S1b and S3.
