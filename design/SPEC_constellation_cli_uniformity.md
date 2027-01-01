# SPEC — constellation CLI uniformity (`md`, `mk`, `ms`, `mt`, `mnemonic`)

**Status:** DRAFT, R0 round 0 folded 2026-08-26. The round returned **NOT GREEN
— 4 Critical / 11 Important / 6 Minor / 2 Nit**; this revision responds to all
23. The verbatim report is `design/agent-reports/R0-cli-uniformity-spec-round0.md`
and the disposition table is `design/agent-reports/R0-cli-uniformity-fold-round0.md`.
**No code may be written until a round closes 0C/0I** (project CLAUDE.md — this
is risk-set work: it changes normative CLI behaviour and it touches secret and
bearer material).

**Goal, in the operator's words:**

> *"The goal is for the user to not care if they are dealing with mk or md or mt
> or ms."*

**Every measurement in this document was re-run against the built binaries
during the fold.** Where round 0 and the fold disagree, the fold's number is the
one written down and the disagreement is named at the point it occurs.

---

## 1. The finding that motivates all of it

**The safety gradient runs backwards.** Measured 2026-08-26 against the built
binaries, not read from source:

| tool | material it handles | material on argv | its advice for stdout |
| --- | --- | --- | --- |
| `mt` | one transaction — spends once | **refused, exit 1**, with purge advice | refuses mode 0644, names three remedies |
| `ms` | **BIP-39 seed entropy — spends everything, forever** | **accepted silently**, exit 0 | *"redirect … e.g. `> file.txt`"* |

`ms encode --phrase "<12 words>"` exits 0 and says nothing about that phrase now
being in shell history and in `ps`. Its stderr then recommends `> file.txt`,
which under the default umask produces **mode 0644** — the exact disposal `me`
and `mt` refuse (F-244, F-252): at exit 2 (`me`) and 1 (`mt`) when measured,
and both at exit 8 (REFUSED) since `SPEC_constellation_exit_codes.md`.

**The tool holding the most dangerous material in the constellation has the
weakest handling of it.**

**Correction folded from round 0 (I-9).** An earlier draft of this table gave
`mt`'s argv refusal as exit 3. It is **exit 1**. `mt` returns only
`ExitCode::SUCCESS` and `ExitCode::FAILURE` (`mt-cli`'s main module, **lines 237, 253 and 256** (sibling repo))
and no third code exists anywhere in `mnemonic-transaction/crates`. Reproduced:
`mt encode --qr "$(cat tx.hex)"` prints the refusal and exits **1**. `mt`
therefore has **no distinguishable exit code for a refusal**, which is an input
to the exit-code table in §6f rather than a defect in `mt`.

## 2. What is already uniform, and what is not

**The verbs are already uniform.** `encode`, `decode`, `verify`, `inspect` exist
in all four. Nothing in this spec changes a verb name. What diverges is
everything around them.

Measured, all cells re-run during the fold:

| | `md` | `mk` | `ms` | `mt` |
| --- | --- | --- | --- | --- |
| `--json` | yes | yes | yes | yes |
| `--in FILE` | — | `--keys FILE` only | — | **yes** |
| `--out FILE` | — | — | — | — |
| `-` for stdin | **`repair` only** | all 5 artifact verbs, and `--keys -` | **documented** on 7 of 8; `combine` implements it UNDOCUMENTED | default, plus bare `-` |
| `--group-size` default | **5** | **5** | **5** | **off** |
| separator choices | space, hyphen, comma | space, hyphen, comma | space, hyphen, comma | whitespace only |
| non-artifact lines on stdout | **`chunk-set-id:`, chunked output ONLY** | **none, ever** | none | none |
| material on argv | positional | flags | `--phrase` | **refused (SPEC_mt_v0_1 section 8.2f)** |
| stdout bytes on failure | **0** | **0** | **0** | **0** |
| exit code, clap usage error | 2 | 64 | 64 | 2 |
| exit code, invalid artifact | 1 | **2** | 1 | 1 |

**The `mk` and `md` header cells are corrections folded from round 0 (I-1), and
they change what P3 has to do.**

- **`mk` emits no `chunk-set-id:` header, ever** — not even on a 2-chunk card.
  Measured: `mk encode --xpub … --origin-fingerprint … --origin-path … 
  --policy-id-stub 11223344` prints two `mk1` lines and nothing else on stdout.
  There is no such `println!` anywhere in `mk-cli`; `--chunk-set-id` exists only
  as an *input* flag. **`mk` has no header to remove.**
- **`md` emits the header only on the chunked branch** — one emission site,
  `descriptor-mnemonic/crates/md-cli/src/cmd/encode.rs:172`, inside the arm that
  chunks. Measured: `md encode 'wpkh(@0/<0;1>/*)'` prints no header;
  `--force-chunked`, or a keyed 2-of-2 that chunks naturally, prints one.

**The pipeline-safety invariant holds for a SINGLE producer**: every tool
contributes 0 bytes to stdout on a failure path. That matters because `fish`
reports a pipeline's status as the LAST command's, so a failed upstream is
invisible except by its silence.

**It does NOT hold for the composition D1 mandates, and that is C-1.** Zero
bytes from producer 3 of 3 is not silence — it is a shorter payload that packs
clean at exit 0. An earlier draft of this section called the invariant the one
thing here that needed no work; **that claim is retracted**, and §6g is the
response. (Described rather than quoted — the exact phrasing is a swept term in
`design/SUPERSEDED_TERMS.txt`, and reproducing it here would make the sweep red
for prose that is doing its job.)

## 2a. The affected surface is larger than four CLIs

Round 0 found a fifth CLI (I-4) and a sixth repo (I-11). The fold measured both
and found the reach wider than reported. **The spec's title now names five
CLIs, and this section is the scope statement the phasing in §7 must cover.**

**`mnemonic` (`/scratch/code/shibboleth/mnemonic-toolkit`) is a fifth
constellation CLI**, binary built at `target/debug/mnemonic`, and it is inside
**three** of this spec's decisions, not just the exit-code one:

- **D3 (argv).** `mnemonic bundle` takes `--passphrase <PASSPHRASE>` on argv.
  It *also* ships `--passphrase-stdin` — **an existing in-constellation
  precedent for D3's private channel**, which this spec previously cited only
  from `mt`.
- **D4 and §6c (grouping).** `mnemonic bundle` carries `--group-size` defaulting
  to **5**, `--separator` accepting **space, hyphen, comma**, and
  `--no-engraving-card` — the same surface §6c removes from the other three.
- **The D26 exit-code parity ruling names it explicitly** (§6f).

**`mnemonic-gui` (`/scratch/code/shibboleth/mnemonic-gui`) hand-mirrors the flag
surface §6 changes, and its drift gate is scoped to exclude most of it.**
Measured during the fold — wider than round 0 reported:

- `const SEPARATORS: &[&str] = &["space", "hyphen", "comma"];` in **four**
  schema files: `mnemonic-gui`'s `schema/md.rs`, **line 24**, `mnemonic-gui`'s `schema/mk.rs`, **line 15**, `mnemonic-gui`'s `schema/ms.rs`, **line 33**, `mnemonic-gui`'s `schema/mnemonic.rs`, **line 47**.
  Round 0 named two of the four.
- `default_value: Some("5")` at **eight** sites across those same four files
  (`mnemonic-gui`'s `schema/md.rs`, **line 77**, `mnemonic-gui`'s `schema/mk.rs`, **line 71**, `mnemonic-gui`'s `schema/ms.rs`, **line 78**, `mnemonic-gui`'s `schema/ms.rs`, **line 414**, and four in `mnemonic.rs`).
  Round 0 counted seven and missed `mnemonic-gui`'s `schema/md.rs`, **line 77**.
- The drift gate disqualifies itself for exactly the CLIs this spec changes.
  `mnemonic-gui/tests/schema_mirror_defaults_drift.rs` states its scope as
  `mnemonic` only, and calls extending it to `md`/`ms`/`mk` a follow-on
  deliberately left out of that cycle.

So flipping the `--group-size` default and removing `hyphen`/`comma` produces
**zero test failures in the GUI**, and the GUI keeps offering a dropdown value
the CLI has deleted.

**One correction to round 0's premise, measured.** I-11 asserts that *all four*
CLIs carry a `gui-schema` subcommand. They do not: `md`, `mk`, `ms` and
`mnemonic` do; **`mt` does not** (`mt --help` contains no `gui-schema`). The
finding stands and is if anything sharper — the published-schema set is exactly
the set whose flags §6 rewrites, minus the one tool that already behaves.

**`mnemonic-engrave` — this repo — is itself an affected repo (I-10)**, through
its committed journey drivers. See §7 P2 and P3.

## 3. THE DEFAULT OUTPUT OF THREE TOOLS CANNOT BE PACKED

The decisive measurement, and the reason this is a defect rather than a
preference:

Every row below is `ms encode --phrase <the all-abandon BIP-39 test vector>
<the flag in column one>` piped into `me sysw pack --no-passphrase`:

| `ms encode …` | piped into `me sysw pack --no-passphrase` |
| --- | --- |
| **default** (grouped by 5, space separator) | **exit 4 — "not a form this container can place"** |
| `--separator hyphen` | **exit 4** |
| `--group-size 0` | **exit 0, 102-byte payload** |

**`--no-passphrase` is load-bearing in that column and is stated because round 3
(I-3) measured 118 without it and reported the 102 as wrong.** Both numbers are
correct: an `ms1` record is secret-class, so `me sysw pack` SEALS by default —
118 sealed, 102 unsealed. The finding was right about the defect and wrong about
the cause. **The defect is that the row did not say which invocation it came
from**, which is the third time this document has carried a number whose command
was implicit (see also §6g and §6e).

The same holds for `md`. Ungrouped and unchunked, `md encode --group-size 0`
piped into `me sysw pack` gives exit 0. Add the `grep` that strips the header
and a **chunking** policy works too. The `--group-size 0` and the `grep` are
precisely the two defects — the flag works around the grouped default, the grep
works around the `chunk-set-id:` header.

**Measured during the fold, and this is the case P3's gate must use.** A keyed
2-of-2 chunks into four `md1` strings preceded by one header line; piped
straight into `me sysw pack` it fails at **exit 4, on record 0** — record 0
being the header. An unchunked policy emits no header and so **cannot exercise
the defect at all**, which is why §7 P3's gate is pinned to a chunking policy.

**So a user today must know two workarounds to compose anything.** That is the
"not care" requirement, unmet.

Grouping is a display concern by these tools' own admission — `md`'s help says
*"Display only; `--json` stays unbroken."* It is already understood as
presentation. It simply leaks into the canonical artifact.

## 4. The principle

**Generalise `SPEC_mt_v0_1` section 3b to the others.** Verbatim, from that
section:

> *"stdout carries the artifact, stderr carries everything the human must see."*

**Provenance correction, found during the fold and missed by round 0.** An
earlier draft of this section carried a *different* sentence in a block quote,
attributed to the same place, ruling that grouping is opt-in and that the
canonical artifact is ungrouped. **That sentence does not appear anywhere in
`SPEC_mt_v0_1.md`.** Its nearest ancestor is a *proposal* in
`design/agent-reports/R6-lens-implementability.md:489`, which recommended adding
such a ruling and explicitly said either direction would do so long as one was
chosen. So the spec's stated principle was a paraphrase of a review agent's
suggestion, presented as a verbatim quotation of a normative document. The real
sentence above is the citable one, it is in section 3b, and it says what this
spec needs. The ungrouped-canonical rule is therefore **this spec's ruling (D4),
not an inherited one**, and §6b states it in its own voice.

Every divergence in §2 is a violation of one rule:

> **stdout carries the canonical artifact and nothing else. Presentation goes to
> stderr. Secret and bearer material never arrives on argv.**

**The last clause carries D3's qualifier deliberately (I-6), and the qualifier
is load-bearing.** An absolute *"material never arrives on argv"* would delete
`md`'s and `mk`'s positionals, breaking every documented invocation of both.
`mt`'s own shipped refusal rules the other way in as many words: *"md and mk DO
take their strings as arguments; md1/mk1 are watch-only, so a leak there costs
privacy rather than the money."* `md`'s and `mk`'s stderr agree — *"stdout is
watch-only — public keys only, cannot spend"*. **Watch-only material stays on
argv.** §6d enumerates what does not.

`mt` is the only tool that obeys the rule, and the only one that composes.

> **On citations in this document.** `path:line` references are written in
> citation form **only for files in this repo**, so `scripts/plan-cite-check.sh`
> resolves them. References into sibling repos — `mnemonic-transaction`,
> `mnemonic-gui` — name the module and line in prose instead. That is
> deliberate: the gate resolves against this repo and the fork root, so a
> citation-shaped sibling path reports DANGLING forever and trains a reader to
> skim the gate's output. **They are verified by hand and must be re-verified by
> hand.** (Established 2026-08-27, when this gate was first run against this
> document and returned 4 of 19 resolving, 14 dangling — every one of them a
> bare filename or a sibling path.)

## 5. Decisions taken (operator, 2026-08-26)

| # | Decision | Rejected alternatives |
| --- | --- | --- |
| D1 | **Composition is a shell pipeline into `me sysw pack`.** No new umbrella binary. | a new `m` front-end that sniffs and dispatches |
| D2 | **Host-side only this cycle.** "Engravable as plaintext in a QR" for `md`/`mk`/`ms` needs new record classes and device rendering; it becomes its own spec with a firmware gate. | doing both at once; device first |
| D3 | **Refuse secret/bearer material on argv, with `--allow-argv-secret`.** | refusing with no override; warning only; a declared-posture mechanism |
| D4 | **stdout is canonical (ungrouped); the grouped form moves to the stderr engraving card.** **REVERSED by Brian 2026-11-22 — see "D4 reversed" below.** | flipping the default only; teaching `me sysw pack` to strip separators |
| D5 | **One shared crate owns the IO + safety layer**, depended on by **all six** — `md`, `mk`, `ms`, `mt`, `me`, and the toolkit. | spec + conformance vectors with copied code; a pure-logic crate with per-repo flag wiring |
| D6 | **`me sysw pack --expect <kinds>` closes C-1**, opt-in, keyed on kinds. | a record COUNT; a conjunction-shaped acceptance form; `pack` running the producers itself |
| D7 | **This cycle makes the encoding tier UNIFORM and RELOCATES nothing** (§9a). Tier placement is its own cycle. | bundling relocation into this cycle, which would make symmetry wait on placement |

**On D3's rejected third option, recorded so it is not revisited.** A declared
machine posture — an environment variable or config file saying *"this box is
single-user and ephemeral, so argv is safe here"* — was proposed during the fold
and **declined by the operator**: *"We don't have to split hairs so finely.
Refuse argv with override is fine."* The override **is** the escape hatch for
the offline, Tails and satellite-link cases; it does not need a second mechanism
on top of it.

**On D4's rejected third option, recorded so it is not revisited:** teaching
`me sysw pack` to strip separators would make admission LOOSER on the
funds-sensitive side. `me` refuses an elided `md1` deliberately; *"strip whatever
looks like a separator"* is how a mangled string gets silently accepted.

**D4 reversed (Brian 2026-11-22, typed "B").** `ms`, `md` and `mk` print their
string **once, on stdout**; the grouped stderr copy is dropped everywhere. `mt
encode` and `mnemonic bundle` already behave this way and are the model. What
D4 got right stands: **stdout is the canonical artifact and the default is
ungrouped**, so `ms encode | me sysw pack`, `md encode | me sysw pack` and `mk
encode | me sysw pack` still need no `--group-size 0` and no `grep`. What is
reversed is where the grouped form lives: it is **stdout, on request**
(`--group-size N`, default `0`), not a second copy on stderr. The reason is the
one Brian saw: every successful `encode` printed the same string twice, once
plain and once grouped, and no consumer read the second copy (the 2026-11-22
sweep: `coordinator/agent-reports/fix-doc-single-print.md`). The per-repo
changes are `design/FIX_ms_single_print.md` (mnemonic-secret),
`design/FIX_md_single_print.md` (descriptor-mnemonic) and
`design/FIX_mk_single_print.md` (mnemonic-key).

**On D5:** four copies of one rule is the shape that let `pack` and
`pack_deterministic` drift until a vector round-trip caught it — that module's
own comment records it. §6 of this document is a fifth copy risk in waiting.
Round 0's I-5 correctly attacked the *precedent* originally cited for D5; the
mechanism is now decided rather than gestured at, below.

### 5a. The distribution mechanism, decided

**Ruled by an architect consult 2026-08-26** (`design/agent-reports/ARCH-toolkit-vs-shared-crate.md`),
after the operator asked whether `mnemonic-toolkit` should be the home instead
of a new crate. **It should not**, and the reason is a hard constraint rather
than a preference:

- **`md-cli`, `mk-cli` and `ms-cli` are published crates.** A published crate
  **cannot carry a git or path dependency**. So whatever they share must itself
  be a published crates.io crate.
- **`mnemonic-toolkit` is not on crates.io and cannot publish as it stands** — it
  holds a bare `path` dependency on `wc-codec` (`crates/mnemonic-toolkit/Cargo.toml:37`,
  no version), which `cargo publish` refuses. Verified locally.
- Its dependency closure — miniscript, bitcoin, aes, bip38, bip322 — would be
  dragged into `mt-cli`, which has three dependencies today.
- It builds correctly only under a workspace `[patch.crates-io]` miniscript
  git-rev pin, **and a patch does not propagate to dependents.**
- **The coupling direction is backwards.** The toolkit's argv machinery is
  *warning*-grade (`secret_in_argv_warning`, no refusal, no override); the
  *refusal*-grade reference code D5 extracts lives in `me-cli` and `mt-cli`.

**And it fails the tier model outright:** every encoding binary would depend on
the fancy-processing tier. Under the operator's three tiers the IO+safety layer
fits **none** of them, which is precisely why it is a fourth, foundation-tier
thing — a small crate that the toolkit becomes the **sixth consumer** of, not
the home of.

**So:** a new crate — **`mnemonic-io-lib`** — hosted this cycle as a workspace member of
`mnemonic-engrave` for extraction locality, **published to crates.io at 0.1.0
when P0 closes GREEN**, publication operator-gated.

**The name is proposed here rather than left to the plan (C-d)**, because it is
baked into **six** `Cargo.toml`s (D5's enumerated consumers), every `use` site,
and a registry publish that
cannot be taken back. **The name is RULED below (`mnemonic-io-lib`, operator,
2026-08-26). It deliberately does not follow either existing suffix — see the
measurement for why the convention needs a third.**

The 21 first-party crates use `<format-prefix>-<layer>[-<qualifier>]`:

| prefix | means | layers seen |
| --- | --- | --- |
| `md` `mk` `ms` `mt` `wc` | a **format**, not a binary (`wc` has no binary) | `-codec`, `-cli` |
| qualifier | optional, always last | `-fuzz`, `-examples` |

**`-cli` always means "this crate builds a binary"** — `md-cli`, `mk-cli`,
`ms-cli`, `mt-cli` are the binary crates themselves. A shared *library* named
`m-cli-io` would be the only `-cli` crate producing no binary, and `m` names no
format. So the earlier claim that it followed the `mt-codec` / `wc-codec`
precedent was wrong: those are format codecs, and this crate is neither a format
nor a codec.

**The convention has no slot for this crate**, because every existing one is
either a format codec or a binary, and this is the first shared non-codec
library.

**Could it be a codec instead? No — measured, not argued.** The operator asked,
and the codec tier turns out to be defined by a property this crate is the exact
negation of:

```
$ grep -rlE 'use std::io|std::fs|clap|stdin|stdout' <crate>/src | wc -l
  mt-codec 0    md-codec 0    ms-codec 0    mk-codec 1
```

**The codec LIBRARIES are 4 for 4 pure** — no IO, no filesystem, no clap, no
process. `mk-codec`'s single hit is `src/bin/gen_mk_vectors.rs`, a maintainer
tool that happens to live in the crate, not the library. A codec here is a pure
transform: bytes ↔ `m*1` string, and nothing else.

**The IO + safety layer is entirely the things a codec contains none of** —
channels (`--in`/`--out`/`-`), policy (argv refusal, world-readable refusal),
and process (exit codes). Naming it `-codec` would break the one property that
makes the codec tier legible, and a reader who opened it expecting a pure
transform would find `std::fs` on the first page.

**So the convention needs a third layer**, which is a smaller invention than
misusing either existing one. It already has `-codec` for the pure format
transform and `-cli` for the runnable binary; this is shared runtime plumbing
and is neither.

### 5a-i. The name: `mnemonic-io-lib` (operator, 2026-08-26)

**Two candidates were rejected on measurements, and the second reversed the
author's own recommendation.**

- **`m-cli-io` — rejected.** `-cli` marks a crate that builds a binary in **5 of
  5** cases; this builds none. `m` names no format.
- **`mnemonic-io-codec` — rejected.** `-codec` does partition library-from-binary
  perfectly today — **5 of 5 `-codec` crates are `lib.rs` with no `main.rs`; 4 of
  the 5 `-cli` crates are the reverse, and the fifth, `me-cli`, is both** — so the
  instinct was sound. (An earlier revision said "4 of 4", which reached the right
  conclusion by quietly dropping the one crate that complicates it.) But `-codec` carries
  a second meaning — **purity** — and this crate is its negation.
- **`mnemonic-io` — rejected**, and this is the one that overturned the
  recommendation. General Rust idiom treats `-lib` as redundant, but idiom is not
  what a reader of *this* tree applies. Measured from the manifests:

```
$ grep -A2 '^\[lib\]' mnemonic-engrave/crates/me-cli/Cargo.toml
  [lib]
  name = "mnemonic_engrave"
  path = "src/lib.rs"
```

**No `mnemonic-*` package is library-ONLY — all three ship a binary**, and
`mnemonic-engrave` and `mnemonic-toolkit` ship a lib target *as well*
(`mnemonic-engrave` is published and renders at `docs.rs/mnemonic-engrave`). So
the prefix reliably signals *a program you can run*, and `mnemonic-io` would
read as a fourth.

**An earlier revision asserted the prefix had no library at all — false, and its
evidence could not have shown otherwise.** (The claim is described rather than
quoted: quoting a retracted string re-mints it, which is how this document has
re-created eight of them, every one caught by re-running a sweep and none by
re-reading.) It cited `cargo install
--list` — a command that enumerates installed **binaries by construction** and
can therefore never exhibit a library. **A tool that cannot express the negative
you are asserting is not evidence for it**; this is the same shape as an earlier
cell in §6f measured with a subcommand that does not exist. The corrected fact
still supports the suffix: *library-only* is what the prefix has never meant.

Cargo itself would not be fooled — a crate is a library by having `src/lib.rs`
and no `[[bin]]`, and `cargo install` would refuse it — but the name goes into
**six** manifests and every `use` site, which are read by people.

**`-lib` therefore does real work here rather than being noise**: it
disambiguates against a prefix that currently means binary. That is a
tree-specific fact, and applying general idiom without checking it is the same
error that produced `m-cli-io`.

**APPROVED by the operator, 2026-08-26, and confirmed available the same day:**

```
$ curl -s -o /dev/null -w '%{http_code}' -A 'name-check' \
    https://crates.io/api/v1/crates/serde            # control: must be 200
  200
$ ... -A 'name-check' .../mnemonic-io-lib
  404
$ ... -A 'name-check' .../mnemonic_io_lib
  404
```

**`-A` is load-bearing and the `serde` control is the gate, not decoration.**
crates.io rejects a user-agent-less request with **403 — for every name, taken
or free**. An earlier revision recorded the command without `-A` while having
run it with, so as written it returned 403 for `mnemonic-io-lib` *and* for
`serde`, and could not distinguish them. **Check the control first: if `serde`
does not return 200, the request is not being answered and no 404 below it means
anything.**

**Both forms checked, and that is the point rather than thoroughness for its own
sake:** crates.io treats `-` and `_` as colliding, so a name is only free when
neither spelling is registered. Checked now because an unavailable name costs one
line of this plan today and a rename across six manifests once the code exists.

**A 404 is availability at a moment, not a reservation.** Nothing holds the name
until P0 publishes, so P0 re-checks immediately before the irreversible step
rather than trusting this line. **P0 must confirm the name is free on crates.io before publishing**;
an unavailable name is a rename across six manifests if it is discovered after
the code is written, and one line of the plan if it is discovered before.

**All six binaries are consumers, `me` included (C-d).** `me` is the donor of
`write_private` and `is_argv_forbidden`, and donating is not the same as being
exempt: if `me` keeps its own copies, the two implementations diverge on the day
the crate ships, which is the exact condition D5 exists to prevent. Concretely,
§6d rules the argv override's own parse must run on raw argv, and `me` currently
ships it as an ordinary clap flag (`crates/me-cli/src/main.rs:252`, `#[arg(long)]
allow_argv_secret`) — so `me` is not already compliant, and no phase owned that
fix until now. **P0 owns it.** Hosting it here is recorded
as **symmetry debt with a non-breaking reversal path** — once the crate is on
crates.io its repository may move at zero cost to consumers.

**Two boundary lines on what it may hold**, because a foundation crate that
grows is the next drift:

- **No display grouping.** The canonical layer already exists in
  `mnemonic-toolkit::display_grouping`, and the four encoders' copies are
  provably in lockstep via checksum-gated vectors. The new crate must not become
  the fifth copy.
- **No container vocabulary.** Record classes, prefixes and payload grammar
  belong to `me`; see §9a. **This does NOT exclude the vocabulary for
  describing what a write gate MEASURED** — the two are different things, and
  the third line below is why.
- **MECHANISM, not policy — corrected after the io-seam review
  (`DESIGN-io-seam.md`, 2026-08-26).** The first draft of this crate assumed
  policy was the valuable half. **It is backwards.** Measured:

  | | `me` | `mt` |
  | --- | --- | --- |
  | disqualifying mask | `0o044` (`crates/me-cli/src/main.rs:912`) | `0o077` (`mt-cli`'s validate module, **line 585** (sibling repo)) |
  | stdout at mode 0620 | **exit 0, 733 bytes written** | **exit 1, REFUSED** |
  | stdout at mode 0600 (control) | exit 0 | exit 0 |

  The `fstat`-and-extract-mode *mechanism* is duplicated near-byte-identically
  between the two, comments included. The **policy** — which bits disqualify,
  whether a terminal is refused, what remedy to offer — is where they have been
  deliberately ruled to differ, and `mt` is arguably right that a
  group-*writable* destination is a hazard `me` currently ignores.

  **So the crate holds the mechanism and lets each binary keep its policy.**
  Hoisting policy would force a disagreement neither tool has agreed to settle,
  and would do it inside a shared dependency where the argument is hardest to
  have.
- **DO hold the vocabulary for what was measured**, and F-259/F-260 are the
  argument. Both tools currently ship a message hard-coded to their rule's
  *name* rather than derived from the observation: `me` calls a
  declared-non-secret zeros image *BEARER*; `mt` calls mode 0620 a mode that
  *"grants read to group or others"* when `0620 & 0o044 == 0` and no read bit
  is set outside owner. **A message derived from the observed mode cannot make
  either error; a hard-coded string can and does — twice, in two repos, found
  the same day.** F-259 traces to a `bool` two callers read differently, which
  is precisely what a shared type prevents.

**D3 is already implemented in `me`, and that is the reference.** Measured in
the main checkout's working tree during the fold: `me sysw pack` refuses secret
**and** bearer records on argv, keyed on `Class::is_argv_forbidden()`
(`is_secret() || is_bearer()`), with `--allow-argv-secret` as the override and a
remedy block that names per-shell purge commands. Its doc comment carries the
operator's ruling of 2026-08-26: *"we want uniform behavior with secret bearing
between ms1 and passwords and mt1 to the extent we can."* **P0 extracts that
code; it does not re-derive it.**

*(An earlier revision warned that this work was newer than the branch the spec
was folded on. That was true while the fold was in flight and is false now: the
merge landed both, and `Class::is_argv_forbidden` is in this branch's source.
Kept as a note rather than deleted, because it is the second branch-relative
claim this spec has had to retract — a statement whose truth depends on which
commit you are standing on does not belong in a spec.)*

### 5b. The four verbs, decided (operator, 2026-08-26)

**`encode`, `decode`, `verify` and `inspect` live in every `m*-cli` binary.
They are basic m-string manipulations.**

That is the operator's wording, and the second sentence is the load-bearing half:
it gives the **criterion**, not just the placement. A verb belongs in an encoding
binary when it is a basic manipulation of an `m*1` string — parse it, emit it,
check it, describe it. Anything that is not is a different tier's work.

**This is already true and is now an invariant rather than a coincidence.**
Measured across the four encoders:

| binary | has all four? | verbs beyond the four |
| --- | --- | --- |
| `mt` | yes | `repair` (added 2026-11-28; none before; moving to `mnemonic`, §5c) |
| `md` | yes | `bytecode` `vectors` `compile` `descriptor` `address` `repair` `gui-schema` `gen-man` |
| `mk` | yes | `vectors` `address` `derive` `repair` `gui-schema` `gen-man` |
| `ms` | yes | `derive` `split` `combine` `vectors` `repair` `gui-schema` `gen-man` |

**Two consequences follow, and only the first is settled.**

**Settled:** the four are uniform across all four binaries — same names, same
semantics, same channels, same exit codes. That is this spec's whole subject, and
§6's tables now have a decided scope rather than an assumed one. A binary missing
one of the four, or spelling it differently, is a defect. **P0's gate asserts all
four exist on all four**, which is cheap and currently passes.

**SETTLED BELOW IN §5c** — the measurement here is the data §5c reasons from, and
was written before it. The question it framed was whether the verbs in the right
column belong where they are. `mt` carried exactly the four (it has carried
`repair` too since 2026-11-28) and is the shape the criterion describes; `md`, `mk` and `ms` have each accreted work that reads as
fancy-processing tier — `split`/`combine` is secret sharing, `compile`/
`descriptor` is miniscript processing, `derive` is key derivation, and
`repair` is duplicated in the toolkit as well. **§5c answers it: five move and
`repair` stays — decided here, executed by the tier cycle.** (2026-11-28:
`repair` moves too, §5c.) This paragraph is
the measurement that ruling reasons from, kept so the decision is traceable to
data rather than impression.

**The shared crate holds none of these verbs.** It holds what sits underneath
them — `--in`/`--out`/`-`, the argv guard, the write gate, the exit-code table,
the shell-purge remedy text. `mt encode` stays `mt encode`; only the plumbing it
calls becomes common. Recorded because "shared crate" reads like somewhere things
get moved to, and nothing moves.

### 5c. What moves to the toolkit, decided (operator, 2026-08-26)

**Ruled, verbatim:** *"Split combine compile and stuff like that go to toolkit"*,
*"Derive should move to toolkit"*, *"Address stuff should move to toolkit"*, and
*"Repair can stay with m\*-cli binary"*.

This settles what §5b parked. Applying §5b's criterion — a verb stays when it is a
**basic manipulation of an `m*1` string**:

| verb | in | ruling |
| --- | --- | --- |
| `split` | `ms` | **→ toolkit** (secret sharing) |
| `combine` | `ms` | **→ toolkit** (secret sharing) |
| `compile` | `md` | **→ toolkit** (miniscript processing) |
| `derive` | `mk`, `ms` | **→ toolkit** (key derivation) |
| `address` | `md`, `mk` | **→ toolkit** (address derivation) |
| `repair` | `md`, `mk`, `ms`, `mt` | **→ toolkit** (`mnemonic repair`), Brian 2026-11-28 (below). Ruled STAYS on 2026-08-26; `mt` added 2026-11-28 (`SPEC_mt_v0_1.md` decision 1f). Under option A (decided, Brian 2026-11-29) the four verbs become hidden, then are removed; `mr1` is in scope (Brian, 2026-11-29), designed in a SPEC_repair_move revision before its build; until then `mr repair` is unchanged |

**`repair` MOVES: the fourth ruling, 2026-11-28.** Brian: *"work on mnemonic
repair and then move and update docs"*. The move is specified in
mnemonic-toolkit `design/SPEC_repair_move.md`, and its decisions (Brian, 2026-11-29) are:

- **Option A.** `mnemonic repair` takes `md1`, `mk1`, `ms1` and, new, `mt1`
  (`--mt1`, which runs `mt`'s own repair code in process). `repair` in `md`,
  `mk`, `ms` and `mt` becomes hidden: it still runs, with the same output and
  exit status, prints one stderr note naming `mnemonic repair`, and is removed
  in a later release.
- **`mr1` is in scope, designed later.** `mr1` is in scope (Brian, 2026-11-29: mr-codec is published in `bg002h/mnemonic-refugium-alpha`). Its design, including whether `mr repair` is hidden and removed on the same schedule, is decided in a revision of mnemonic-toolkit `design/SPEC_repair_move.md` before the mr1 build (§9 there); until then `mr repair` is unchanged.
- **The criterion is not reversed.** Repairing a damaged `m*1` string is still
  a basic manipulation of one. What moved is the place that does it for all of
  them at once: `mnemonic` already repaired `md1`, `mk1` and `ms1`, so five
  copies of one job become one, and the per-format verbs would otherwise be
  duplicates kept in lockstep forever.

The 2026-08-26 reasoning below is kept as the record of the third ruling.

**`repair` was ruled three times and settled on staying.** Recorded because the
reversal is the useful part: it is the only one of the six that carries a
cross-CLI normative rule. **D26's parity set is `md repair` / `mk repair` /
`ms repair` / `mnemonic repair`**, quoted in `md repair --help`'s own shipped
text and governing §6f's exit-code table, and `repair` is **referenced throughout
this document** — run `grep -ic repair` for the current figure.

**No count and no ranking is quoted here, and the history is why.** The number is
self-referential, so prose stating it falsifies itself as it is written: one
revision said 31, its correction said 39 and was 41 on arrival, and the
correction after *that* called `repair` the most-referenced verb — which is also
false, `encode` is ahead of it. **Three wrong claims, each written inside the fix
for the previous one.** The command is the claim. Moving it would have collapsed that set to one member and made
three things false rather than outdated — the shipped help text, §6f's three
encoder rows, and D26's normative statement.

**After the 2026-11-28 move, D26's parity set becomes a transition set.** While
the per-format verbs are hidden, `mnemonic repair` and each hidden verb must
agree, and a parity harness in the toolkit compares them (exit status and
stdout exactly, stderr after named normalisations). After removal the set is
`mnemonic repair` alone, beside `mr repair` until the mr1 design (SPEC_repair_move §9) decides it. The
paragraph that follows describes the state before the move.

**So D26 is untouched by §5c, and no exit-code work is reopened.** The toolkit
keeps its own `repair` as well; the two disagree by design (`md repair` → 5,
`mnemonic repair` → 4 on the same input), which D26 permits because the codes are
semantic rather than a shared integer. Both keep their verb.

**THESE MOVES ARE DECIDED, NOT SCHEDULED — and this is the sentence that keeps
the plan writable.** D7 (§9a) still holds: **this cycle relocates nothing.**
Every verb above keeps its current home through P0–P4 and receives §6's
uniformity treatment there; **the tier cycle executes the move and carries that
treatment with it.**

Without this, §7 is unbuildable rather than merely imprecise. No phase owns the
migration — across §7's phase rows, `split`, `combine`, `compile` and `address`
appear **zero** times and so does `toolkit` — while §7 P2 *does* schedule
`--in`/argv work **on** `ms split`, `combine` and `derive`. An author reading
§5c as a work order would delete the verbs P2 is told to modify.

**Operator ruling, 2026-08-26:** record the migration, do not absorb it. This
spec is CLI *uniformity* — its decisions are IO and safety and its phases are
structured around adopting the shared crate. Absorbing a verb-relocation
program would roughly double the cycle and delay the shared safety layer, which
is the part carrying security value.

**"And stuff like that" is taken to cover nothing beyond the enumeration
above.** Every subcommand on `md`, `mk` and `ms` is classified in this section —
**12 + 10 + 11 = 33**, measured from each binary's own `--help` excluding
`help` — leaving no residue for a plan author to guess at.

**Two verbs the rulings do not name, classified here under the criterion and
flagged as a READING, not a ruling:**

- **`md descriptor`** — *"Derive bitcoin addresses from a wallet-policy-mode
  descriptor. Emit the CONCRETE output descriptor … for pasting into a
  coordinator."* It **derives addresses**, which is the class just ruled to the
  toolkit. Read as **→ toolkit**.
- **`md bytecode`** — *"Dump the raw payload bits in an annotated layout."* That
  is `inspect` at higher resolution: it describes the `m*1` string's own
  encoding and nothing else. Read as **STAYS**.

**A third class the criterion does not reach, and which cannot move.** `vectors`,
`gui-schema` and `gen-man` are on all three of `md`, `mk` and `ms`. They are
neither m-string manipulation nor fancy processing — they describe or maintain
**the binary itself**:

| verb | what it does | why it stays | strength |
| --- | --- | --- | --- |
| `gen-man` | roff man pages for the CLI tree | reflects that binary's own clap tree | **structural** |
| `gui-schema` | JSON of this CLI's flag surface, consumed by `mnemonic-gui` | describes that binary's own flags | **structural** |
| `vectors` | the SHA-pinned test-vector corpus (maintainer tool) | that format's corpus is pinned in that repo | **locality, not structure** |

**The two strengths are different and the table now says so.** `gen-man` and
`gui-schema` are structural: they reflect the binary's own clap tree and its own
flags, so moving them would require the toolkit to hold every other binary's
clap tree, inverting the dependency. **`vectors` is not — nothing prevents the
toolkit from printing another repo's corpus.** It stays because the corpus is
SHA-pinned where the format lives, which is a locality argument and a weaker
one. An earlier revision grouped all three as structural; that overstated the
case for `vectors`, and a reason stated stronger than it is invites exactly the
re-litigation this paragraph exists to prevent.

## 6. The surface, after

### 6a. Which verbs the stdout rule binds

Round 0's I-7 is correct: §3 and §4 reason entirely about `encode`, and applying
*"the canonical artifact and nothing else"* to every verb silently puts two
tools' machine-readable output in scope for a rewrite that no phase gates.
Measured stdout, per verb:

| verb | `md` | `mk` | `ms` | `mt` |
| --- | --- | --- | --- | --- |
| `encode` | the artifact | the artifact | the artifact | the artifact |
| `decode` | bare template | **labelled table, 5 fields** | **3 labelled lines** | bare hex |
| `verify` | `OK` | report | report | report |
| `inspect` | report | report | **report, 8 fields** | report |

**The rule binds `encode` only, this cycle.**

- **`encode`** — stdout is the canonical artifact, ungrouped by default, nothing
  else. This is the whole of §3's defect. Since D4's reversal (2026-11-22) it is
  also the ONLY place the string is printed: `--group-size N` groups it there,
  on request.
- **`decode`** — **explicitly out of scope, and named so rather than left
  ambiguous.** `mk decode` and `ms decode` emit labelled multi-field reports
  that scripts read today. Changing them is a breaking change to a
  machine-readable surface with no funds-safety argument behind it, and it is
  not what the operator asked for. If it is ever wanted it gets its own phase
  and its own gate.
- **`verify` and `inspect` are REPORT verbs and are exempt.** Their entire
  output is commentary; there is no artifact for the rule to be about.

### 6b. Channels: `--in`, `-`, `--out`

- `--in FILE` — read the tool's **own input material** from a file; `--in -` reads stdin (§6j J1). "Own input
  material" is not a formality: see §10 and C-2 below, where a filename implying
  a *different* artifact is what made the previous acceptance criterion
  unsatisfiable.
- `-` as a positional, and as the value of any flag that names an input file
  (`--in -`, `--keys -`, `--transaction -`, …) — read stdin. Accepted and
  ignored where stdin is already the default (F-250's fix in `mt` is the
  reference implementation). A file literally named `-` is reached as `./-`
  (ruled 2026-12-08; §6j J1).
  **Mostly shipped already, and much more widely than round 0's I-3 implies.**
  Measured per verb: `mk` documents `-` on all five artifact verbs *and* on
  `--keys -`; `ms` documents it on seven of eight, with `decode`, `verify`,
  `inspect` and `derive` reading stdin even when the positional is omitted;
  `md` documents it on `repair` alone. **So the gap is `md`'s four other verbs PLUS
  `mt`'s `decode`, `verify` and `inspect`** — measured, each `error: unexpected
  argument '-' found` at exit 2, where F-250's `mt encode -` exits 1 because it
  accepts `-` and then rejects empty input. Seven verbs plus a `combine` DOC fix,
  not a constellation rollout. §7 P1:980 already scoped it this way and §6b did
  not; an author scoping `-` from §6b alone would have built four of seven. `--in FILE` is the genuinely missing channel: only `mt` has it, and
  `mk` has `--keys FILE` for one flag.
- `--out FILE` — write the artifact to a file, **created 0600 through
  mnemonic-io-lib** (`write_private_new`, or `write_private` under `--replace`:
  §6j J8), never `std::fs::write` (F-244).
- **`--out` refuses an existing file unless `--replace` is given. RULED by the
  operator 2026-12-13** (*"yes overwrite must be confirmed with --replace for
  all constellation"*), replacing the 2026-08-26 ruling (*"--out should
  overwrite files"*). Running the same command twice now exits 8 at the second
  run, and the first artifact is kept; a pipeline that writes the same file
  again adds `--replace`. §6j J8 holds the rule, its texts and its exceptions.
- **stdout is used when `--out` is not given.** An earlier draft said *"when
  neither is given"* after a three-item list (M-5); the antecedent is `--out`
  alone, and the input channel has no bearing on where output goes.
- **`--out -` writes to stdout** (§6j J6): the same bytes, gates, stderr lines
  and exit code as giving no `--out`; refused (exit 64) with `--json` and on
  `ms hashlock --random`. A file named `-` is `--out ./-`.
- `--group-size` / `--separator` group **stdout, on request** (D4 reversed,
  2026-11-22). `--group-size` defaults to `0` (unbroken) on `ms encode`, `md
  encode`, `md descriptor --emit md1` and `mk encode`; `--separator` stays
  whitespace-only (§6c) and defaults to `space`. `--out FILE` receives exactly
  the bytes stdout would have carried, grouped or not, as `mt encode --out`
  does. `--json` ignores both flags (`ms encode --json --out FILE`: FILE is the
  artifact and follows `--group-size`; the JSON report stays unbroken). No
  string is repeated on stderr. Out of scope, unchanged: `ms split` (prints
  each share once, grouped on stdout by default — F-284). `ms hashlock` also
  prints its preimage ms1 once (coordinator ruling 2026-11-22, applying Brian's
  "print once"): in text mode without `--out` its stderr card keeps the grouped
  string, which is then the only copy (stdout never carries it); under `--out
  FILE` the card line reads `preimage (ms1):  written to FILE`, and under
  `--json` it reads `preimage (ms1):  in the JSON (preimage_ms1)`. With both `--out FILE` and `--json` it reads `preimage (ms1):  written to FILE and in the JSON (preimage_ms1)`, and the JSON keeps `preimage_ms1` (architect ruling 2026-11-22, FIX_ms_single_print.md Q1). Under `--out FILE` or `--json` the card prints no form of the preimage (its hex and, under `--json`, its phrase record name where they are) and its first line says where the preimage is; text mode without `--out` is unchanged (architect ruling 2026-11-22).
- **`--json` is UNCHANGED and explicitly OUT OF SCOPE this cycle.**

**On `--json`, correcting a false premise (I-8).** An earlier draft excluded
`--json` on the grounds that it was *already uniform*. It is **unbroken** — all
three genuinely ignore `--group-size` and `--separator`, verified — but it is
not uniform. Measured with identical flags:

| | key holding the artifact | schema key | formatting |
| --- | --- | --- | --- |
| `ms` | `ms1` | `schema_version` (string `"1"`) | compact |
| `mk` | `mk1_strings` | `schema_version` (number `1`) | compact |
| `md` | `phrase` | `schema` (`"md-cli/1"`) | **pretty-printed** |

Three names for the artifact, three schema conventions, one outlier on
formatting. The exclusion stands on its own merits — `--json` is not what makes
a pipeline fail, and widening this cycle to a cross-CLI JSON schema would delay
the funds-safety work in P2 — but it no longer stands on a false claim. Filed as
a follow-up owned by a later cycle, not by this one.

**RULING, new in this fold: `mt` gains `--out` (I-2).** Round 0 is right that
this contradicts a shipped refusal string, and right to demand an explicit
ruling. The refusal `mt` prints today states that `mt` has no `--out` and that
stdout *is* the strings *by design*, citing section 3b. **The fold checked that
citation and section 3b does not say it** — section 3b rules that stdout carries
the artifact and stderr carries what the human must see, which is a rule about
*which stream*, not about whether a file channel exists. So `--out` does not
contradict section 3b; it contradicts only `mt`'s own restatement of it.

The reason to add it is F-244: `--out` exists so the artifact is **created
0600**, which a shell redirect cannot do. `mt`'s current remedies for a
world-readable stdout are `umask 077` and `chmod 600` — remedies that exist
*because* there is no `--out`. Consequences, which P1 owns and must not defer:

- `mt`'s mode-0644 refusal text changes; its remedy list gains `--out`.
- The test asserting that text changes with it. **That is P1's diff, and P1's
  gate below is written to expect it** rather than to forbid it.
- This ruling is **operator-reversible**. If it is reversed, §6b must instead
  carve `mt` out by name, because a silent exception is what round 0 caught.

### 6c. The separator rule

Whitespace only, everywhere. `mt` restricts to whitespace because its decoder
strips whitespace and nothing else, so a hyphen-grouped string is one `mt`'s own
verbs refuse — after the plates are cut.

**The cost is larger than an earlier draft stated (M-2), and stating it
accurately is the point.** That draft said `ms` alone tolerates hyphens on
decode. Measured during the fold, feeding each tool **its own** hyphen-grouped
output back:

| | `--separator hyphen` round-trips? | `--separator comma` offered? |
| --- | --- | --- |
| `md` | **yes, exit 0** | yes |
| `mk` | **yes, exit 0** | yes |
| `ms` | **yes, exit 0** | yes |
| `mnemonic` | offered, not measured | yes |
| `mt` | refuses | not offered |

So the removal costs **two** cosmetic options across **three** measured CLIs and
one unmeasured one, not one option in three — and `comma`, which no earlier
draft mentioned, goes with `hyphen`.

The cross-tool argument is unchanged and still decides it: the card is what a
human types back, and a rule that is safe per-tool and unsafe across tools is
exactly the kind an operator carries between tools. **The cost of uniform
whitespace-only is two cosmetic options; the cost of getting it wrong is a
plate.**

**D4 moved the grouped form "to the stderr engraving card" (M-1), and P3 then
invented a card for `md` and `mk`. D4's reversal (Brian 2026-11-22) removes it
again:** after the reversal no encoder prints its string on stderr. What each
tool's stderr carries on a successful `encode`, text mode:

| | stderr on success, after the reversal |
| --- | --- |
| `md encode` | `chunk-set-id: 0x<5 hex>` (chunked only), the existing advisories, the output-class `note:` |
| `md descriptor --emit md1` | as `md encode`, plus its seating notes |
| `mk encode` | with `--keys` and two or more cards, one `card <i> of <n>: lines <a>-<b>` line per card (the F-311 card boundary); then the output-class `note:` |
| `ms encode` | `word count: <n>`, `language: <l> (BIP-39 checksum valid)` (phrase input only), `passphrase: not stored in ms1 (record separately if used)`, then the private-material `warning:` (only when stdout carries the ms1). `--no-engraving-card` keeps only the `warning:` |
| `mt encode` | unchanged: a report plus a `SUGGESTED LEGEND`, no strings |
| `mnemonic bundle` | unchanged: a metadata panel, no strings |

**A consequence operators must be told about.** The grouped form now exists
only when asked for: `ms encode --group-size 5`, `md encode --group-size 5`,
`mk encode --group-size 5`. A plain `encode` prints the unbroken string, which
every reading verb of every tool accepts, grouped or not.

**Open interaction, for the plan's reconciliation sweep (M-3).** F-245 is open:
`me sysw pack` packs a record's trailing whitespace verbatim into the public
section. Reproduced during the fold — a record with one trailing space is
accepted at exit 0 with no warning. Making the separator whitespace-only makes
whitespace the only thing that can appear inside a grouped string, so the two
decisions meet. Not a blocker for this spec; it must not be discovered late.

### 6d. Argv refusal (D3)

Shape follows `SPEC_mt_v0_1` section 8.2f, which is already tested and already
lands correctly, and `me sysw pack`, which already implements the widened form:

- **The guard runs on raw `std::env::args()` BEFORE any argument parser sees the
  material. This is NORMATIVE, not an implementation note (C-4).**
- **Never echo the argument.** Report the CLASS and the LENGTH, not the value.
  - "Never echo the argument" covers every error path, clap's included; a file is named by its flag.
- Name the private channels: `--in FILE`, `-` for stdin.
- Give the purge commands, per §6h. **The text comes from `me`, and `mt`'s is
  SUPERSEDED — P1 replaces it, and it is a gate item rather than a courtesy.**
  Measured 2026-08-26: `mt`'s `purge_command()` (`mt-cli`'s validate module, **line 541** (sibling repo))
  tells a zsh operator `history -d $HISTCMD && fc -W`, and **`history -d` does
  not delete on zsh** (5.9.2: `-d` is a timestamp display flag) — it reports
  success and purges nothing. Its fish branch says
  `history delete --contains <tx>`, inviting the operator to type the bearer
  material into history **a second time**. `me`'s text matches on the COMMAND
  name and says outright that zsh's `history -d` is not a solution. **§6h is already correct** — it names
  `me` alone as the reference. The site that is wrong is **§7 P0, which extracts
  the text from `mt` and `me` jointly**: from `mt` it ships the trap.
- `--allow-argv-secret` proceeds. It is greppable in a script, so a reviewer can
  find it. **This is the name already shipped on `me sysw pack`.**

**THE DETECTOR — specified, because the two reference implementations disagree
and neither is sufficient (plan-draft C-2).** D5 says P0 extracts this guard
from `mt` and `me`. They do not implement the same thing:

| | detects by | runs | sees a bare passphrase? |
| --- | --- | --- | --- |
| `mt` `command_line_guard` | **shape** (`looks_like_a_transaction`) | pre-clap ✓ | no — arbitrary text has no shape |
| `me` `read_records` | **class** (`classify`) | post-clap ✗ | no — arbitrary text has no class |

So `mnemonic bundle --passphrase <arbitrary text>` is invisible to both, and
`me`'s is post-parser, which C-4 forbids. **P0 cannot "extract" a thing that
does not exist in either source; it must build the union.**

**The detector is TWO layers, and the first is the one both references lack:**

1. **FLAG-KEYED, and this is the primary layer.** A flag declares whether its
   value is secret-bearing, and the value needs no recognisable shape. This is
   how a passphrase — arbitrary text, indistinguishable from a filename — is
   caught at all. **`mnemonic-toolkit` already proves the design**:
   `NodeType::is_argv_secret_bearing` with a lockstep parity test. P0 adopts
   that shape rather than inventing one.
2. **VALUE-SHAPE, additive.** For material arriving positionally, where no flag
   declares it: `tx:` by prefix, `mt1` by HRP, `ms1` by shape, a BIP-39 mnemonic
   by wordlist. The `ms1` shape is read on each `=`- or `:`-separated piece of a
   token and on its tail from each later word, trimmed and lowercased, with
   whitespace, `-`, `,` and non-ASCII characters dropped and ASCII punctuation
   other than `?` trimmed from its ends: `ms1`, then only ASCII letters, digits
   and `?`, 45 or more in all. That is every BIP-93 secret and share, grouped or
   not, and a copy damaged by misreads, `?` erasures or up to three dropped
   characters. A card with text glued to its front or marks between its groups
   is caught when it verifies as BIP-93; such a copy that is also damaged, and
   shorter copies, are not (me-argv-guard-ms1-residue). A BIP-39 phrase is also
   read on a token's runs of ASCII letters: 12, 15, 18, 21 or 24 consecutive
   wordlist words, one space apart, that are every wordlist word of the text
   read, a run that is no wordlist word standing anywhere outside them (words
   typed as separate tokens, or as quoted rows that are not all such phrases,
   are read with the runs beside them, up to a flag,
   `me`'s own subcommand words or a record the override lifts); two or more such
   phrases side by side that together are every wordlist word of the text are
   refused as separate phrases, and 24 words that are one such phrase and also
   two 12-word ones are refused with the file for each reading (a 24-word record
   written exactly as `sysw pack` takes it is not read here:
   me-sysw-24-word-two-readings-notice). Twelve or more consecutive wordlist
   words that are no such phrase, in one token or as separate tokens, are
   refused as a damaged phrase. The runs are also read across tokens, up to a
   flag, `me`'s own subcommand words or a record the override lifts: twelve
   consecutive runs that are each a wordlist word or its first four or more
   letters, but for at most one, are refused as a phrase or a shortened or
   mistyped copy of one. `--allow-argv-secret` lifts only a record `sysw pack`
   admits as written, so never this shape, a phrase typed as separate words or
   rows, nor
   a damaged, shortened or mistyped phrase. It never lifts a record given as an
   option's value on `sysw pack` or `seal` (`--in <record>`); that is refused
   with or without it. Twelve or more consecutive words of one BIP-39 word list
   other than English (lowercased and NFKD-normalised, in one token or across
   tokens) are refused as a phrase in another language, with or without
   `--allow-argv-secret`; no `me` command takes one.
   `mt` has this layer today for its own material (a PSBT, an `mt1` string or
   chunk, hex) and `me` for the classes above; it stays — it catches what
   layer 1 cannot, namely a bearer artifact pasted where no flag named it.

**Both layers run pre-parser (C-4).** Layer 1 needs the flag *names*, which are
static and known without parsing — matching `--phrase` in raw argv is a string
comparison, not a parse. **An implementation that reaches layer 1 by parsing
first has reintroduced the leak C-4 exists to stop.**

**Why the ordering is normative and not an implementation detail.** `mt`'s guard
is correct *only* because it precedes clap. Its own source says so at
`mt-cli`'s main module, **lines 219-238** (sibling repo): the guard sits on `std::env::args()` and runs
before `Cli::parse()`, because when the check lived inside the `encode`
subcommand, clap rejected the unexpected positional first — **and clap's error
message echoed the entire bearer transaction back to stderr.** The refusal
written to stop a leak leaked it itself, through the argument parser.

**That echo is still live and the fold reproduced it.** A token the guard does
not classify as a transaction reaches clap and is printed back verbatim:
`mt encode --qr deadbeefcafe` prints `error: invalid value 'deadbeefcafe' for
'[-]'` and exits **2**. So:

- The override's **own parse** must also happen on raw argv. Wiring
  `--allow-argv-secret` as an ordinary clap flag moves the decision after clap
  and reinstates the leak — and that is the obvious implementation.
- The spec must say what happens to the material **after** the override admits
  it. **Ruling: admitted material is passed to the tool through the same
  internal path as `--in` content, and never re-presented to clap as a
  positional**, because a later, unrelated clap error would echo it.
- *"Never echo the argument"* is a property of **where the check sits in the
  process**, not of the refusal's wording. A spec stating only the wording will
  be implemented as only the wording.

**`mt` gains the override too**, for uniformity — it has none today.

**The channels are enumerated per tool, not left as a shape (I-3).** `ms` alone
has **eight** verbs, and `ms1` strings and codex32 shares are seed-equivalent —
`ms decode <ms1>` prints the mnemonic. Measured usage lines:

| `ms` verb | material channel today | after D3 |
| --- | --- | --- |
| `encode` | `--phrase` / `--hex`, each accepting `-` | add `--in`; argv refused |
| `decode` | positional, or `-`, or omitted | add `--in`; argv refused |
| `verify` | positional, or `-`, or omitted | add `--in`; argv refused |
| `inspect` | positional, or `-`, or omitted | add `--in`; argv refused |
| `repair` | `--ms1`, accepting `-` | add `--in`; argv refused |
| `split` | `--phrase` / `--hex`, each accepting `-` | add `--in`; argv refused |
| `combine` | `-` WORKS but is undocumented; no `--in` | document `-`, add `--in`, then refuse |
| `derive` | positional, or `-`, or omitted | add `--in`; argv refused |

**`ms combine`'s gap is DOCUMENTATION, not capability, and three earlier
revisions of this paragraph got that backwards (plan-draft I-2, close-round
I-1).** Each concluded from `ms combine --help` — which mentions stdin zero
times — that the verb had no private channel, and built P2's "non-negotiable"
ordering on it. **Measured instead of read:**

```
ms split --phrase <vector> -k 2 -n 3 --group-size 0 | head -2 > shares.txt
ms combine - < shares.txt     -> exit 0, secret recovered
```

`-` is **documented** on 7 of 8 verbs and **implemented on all 8**. So refusing
argv on `combine` removes nothing: the recovery path already exists, and an
operator can use it today if they happen to try. What P2 owes there is a `--help`
line and `--in`, not a channel.

**The ordering constraint therefore does not exist**, and P2 no longer rests on
it. Sequencing within P2 is now a preference — do the argv refusal whenever it
suits — rather than a safety requirement. **This is the third time a conclusion
in this document was drawn from a tool's help text rather than the tool**; the
rule that keeps catching it is to run the command. Note that
`ms derive` already ships `--passphrase-stdin`, a second in-constellation
precedent for D3's private channel alongside `mnemonic bundle`'s.

**On the flag's name (M-4), and this is the one round-0 finding this fold
DECLINES.** M-4 argues that `--allow-argv-secret` mis-names bearer material,
since `mt`'s artifact is bearer rather than secret and the spec is careful about
that distinction elsewhere. The argument was sound when it was written and the
fact changed under it. `me sysw pack` now ships `--allow-argv-secret` as the
override for a predicate that is *deliberately* the union of both classes, under
a ruling asking for uniform handling of secret and bearer at a public channel;
its own comment states that the two differ in kind but are the same problem at
argv, so they get the same answer. Renaming is therefore no longer a naming
choice but a rename of shipped surface, against a ruling that says the union is
the point. **Declined. The name is `--allow-argv-secret` in all five CLIs.**

### 6e. The write gate

The layer `me` grew during the 2026-08-25 burndown, generalised — **with one
part of it retracted (C-3).**

- A **world-readable file** is refused, naming the MODE measured and stating that
  only the file's own mode was checked (F-252) — an ancestor directory may
  already make it unreachable.
- `--allow-world-readable` overrides the mode gate. Verified during the fold
  that it does **not** override `me`'s terminal gate, which is correct as
  specified.
- **A refusal about the INPUT outranks one about the destination** (the ordering
  regression the journey caught). Verified in `mt`: with a bad transaction *and*
  a 0644 stdout, the input refusal is printed first.
- **No line carrying SECRET MATERIAL prints until every gate that can abort the
  write has run** (F-246).

**RETRACTED: the terminal gate does NOT generalise (C-3).** An earlier draft
lifted F-253 — a terminal is refused for any artifact that is bearer or secret —
from `me` to all four tools. The fold measured both halves and the lift is
wrong:

- **`me`'s refusal states a reason that is specific to a binary container.** Run
  on a pty, `me sysw pack` refuses at exit 2 and the load-bearing clause is that
  writing there would paint **raw binary** across a scrollback that is often
  logged. `md1`/`mk1`/`ms1`/`mt1` strings and a `tx:` record are short printable
  ASCII that a human must *read* in order to hand-engrave. **The predicate is
  false for all four CLIs.**
- **`mt`, the tool this spec generalises FROM, deliberately prints to a
  terminal.** Measured with the input AND the condition named, because a count without both
  is not a measurement (round-1 B6, round-3 M3): `mt encode --quiet
  --bitcoin-cli /nonexistent --in <file>` on the corpus "even" vector, with
  stderr piped, prints all **six** of that vector's strings and exits **0**. Its bearer-exposure warning fires on the *opposite*
  condition — it warns that stdout is **not** a terminal, so the strings went
  somewhere that keeps them. `mt` treats the terminal as the **safe** disposal
  and the file as the dangerous one. The earlier draft inverted that for its own
  reference implementation.
- **And the gate would not close the hole it names.** Refusing a terminal directs
  the operator to `--out FILE`. To hand-engrave they must then read the file,
  putting the material on the same terminal with no gate in the way — and
  leaving a disk copy that would not otherwise exist. Net effect on `ms encode`:
  a screen-only exposure becomes a screen exposure **plus** a disk artifact.

**Ruling: the terminal gate stays scoped to `me`'s binary container.** It is
justified by binary-in-a-scrollback and by nothing else. `mt`'s
print-to-terminal behaviour is **deliberate and is recorded here as such**, so
that a future reader does not "fix" it. If a terminal gate is ever wanted for
`ms`, it needs its own justification and a remedy the operator can act on
*without* writing the secret to disk — neither of which exists today.

**F-246 is restated narrowly, and the earlier generalisation is withdrawn.**
F-246's actual title (F-246 in this repo's `design/FOLLOWUPS.md`) is that `me sysw pack`
generates and **prints a passphrase** before it validates the records — it is
about emitting *secret material* early, not about any line that describes the
artifact. The broad form would have been a real change to `mt`: measured, `mt
encode` prints its complete report — `TX`, `OUT`, `FEE`, `LOCKTIME`, `INPUTS`,
`STATUS`, `CUT`, `PREFIX` and the full suggested legend, ending at stderr line
69 — and the destination refusal does not appear until line 105. None of that
report is secret material, and printing it before a refusal is not a defect.

*A note on round 0's evidence for this point, since a later reader will check
it.* I-2's quoted reproduction passes `--quiet` and then shows the report lines.
The fold could not reproduce that: with `--quiet` those lines are suppressed
(on the corpus `even` vector, `--quiet` gives **70** stderr lines against **108**
without it — under that exact invocation; the offline flag and the pipe both
move the number, which is why they are stated, and none of `TX`/`CUT`/`PREFIX` appear), and the report appears only
**without** `--quiet`. **The finding is correct and is folded; its evidence
command is not the one that demonstrates it.**

### 6f. Exit codes

An earlier draft disposed of this in one sentence — one table, all four, `mk`'s
2 becomes 1, details deferred to the plan — and supplied no table. Round 0's I-4
is correct that this is not deferrable: the space is a **five**-CLI system with
a recorded cross-CLI ruling that the sentence would have broken.

**The existing ruling, verbatim from `md repair --help`:**

> Exit codes (**D26 cross-CLI parity** with `ms repair` / `mk repair` /
> **`mnemonic repair`**): 0 — every input was already valid (no corrections
> applied) 5 — at least one chunk had corrections applied (REPAIR_APPLIED) 2 —
> atomic-fail […]: ANY chunk failing BCH capacity fails the whole call …

The elision is a citation to D28 of another document's plan. It is dropped
rather than reproduced: it carries a **section sigil**, and this file's
structure gate resolves a bare sigil against *this* document — so quoting it
verbatim would create a cross-reference that passes the gate while pointing at
§1 of this spec, which is exactly the false-clean citation the gate's own
comments warn about.

And `ms repair --help` records a deliberate **divergence** from that parity —
exit **4** rather than 5, because a corrected `ms1` is an unverified candidate
that cannot self-verify. **The non-uniformity is reasoned and load-bearing.**

**Measured where the cell says a number; cells that say "not measured" were
not run.** An earlier header claimed every cell was run while cells in the table said
otherwise — a table cannot assert more than its contents. (How many such cells
is deliberately not quoted: it changed when a row moved, and a pointer naming
"the last row" was falsified by the very edit that repaired the row.)

| CLI | clap usage error | invalid artifact | repair applied | repair uncorrectable |
| --- | --- | --- | --- | --- |
| `md` | 2 | 1 | 5 | 2 |
| `mk` | 64 | **2** | 5 | 2 |
| `ms` | 64 | 1 | **4** | 2 |
| `mt` | 2 | 1 | n/a | n/a |
| `mnemonic` | 64 | **1 or 2 — by input shape (see below)** | **4** | **2** |
| `me` | 2 | 4 = unplaceable record; 2 = terminal refusal; **3 = policy refusal (`EXIT_REFUSED`)** | n/a | n/a |

**Superseded for every row by `SPEC_constellation_exit_codes.md`** (2026-11-26).
The cells above are the measurements this section ruled on, kept as measured.
Under that spec `me` exits 64 for a usage error, 2 for an unplaceable record or
an invalid artifact, 8 for a terminal, world-readable or argv-secret refusal,
and 32 for a failed write.

**`mnemonic`'s two remaining cells are now measured too**, with the verb each
was taken from, because a cell without one is what §6f already had to retract.
**`mnemonic` has no `decode` verb** — its m-format reading verbs are `inspect`,
`convert` and `repair`, and an earlier revision of this cell reported a `decode`
run at 64, which was clap's *unrecognised-subcommand* code rather than anything
the program decided. Measured under verbs that exist, absolute paths, stdin at
`/dev/null`:

```
$ mnemonic inspect notanartifact   -> 2      (unknown HRP)
$ mnemonic inspect md1nonsense     -> 1      (md1 HRP, decode failure)
$ mnemonic repair <uncorrectable>  -> 2
```

**So the invalid-artifact cell is 1 or 2 depending on the input's shape, and the
2 DOES collide with `mk`'s invalid-artifact 2.** That is the collision C-c asked
to be ruled in advance rather than discovered in P0.

**RULING: the collision stands and `mnemonic` is not changed by this cycle.** The
two 2s do not mean the same thing — `mk`'s is *this artifact is invalid*, while
`mnemonic`'s is *this string is not an m-format artifact at all*, a distinction it
can draw because it is the only binary that accepts every HRP. Collapsing them
would lose that. `mnemonic` also sits in a different tier (§9a) and is out of the
shared crate's scope, so P0 has no mechanism to change it. **`mk`'s 2 → 1 remains
the only code this cycle changes** — for the separate reason that `mk` disagrees
with `md` and `ms` on the SAME question, which is a uniformity defect where this
is a tier boundary.

**On `mnemonic repair` — MEASURED at last, and it settles against the ruling
(round-2 N3).** Round 0 inferred this cell from the parity ruling instead of
running it. Round 1 measured 4; the round-1 fold declined to adopt that number
because the controller could not reproduce it, and left the cell empty. **That
refusal was right and the outcome was wrong** — declining to transcribe a
reviewer's figure is discipline; leaving the cell unmeasured afterwards is just
the defect with a different label. Round 2 supplied the input that repairs, and
the controller reproduced it:

```
$ md repair       md1yqpqqzqq8xtwhw4xwn4qh   -> exit 5
$ mnemonic repair md1yqpqqzqq8xtwhw4xwn4qh   -> exit 4
```

Corrupt one character of `md encode`'s own help example. **Both tools apply the
IDENTICAL correction** — each returns `md1yqpqqxqq8xtwhw4xwn4qh` — and they
disagree only on the exit code. `mnemonic` prints an UNVERIFIED banner
explaining its 4: a single-string `md1` has no cross-chunk oracle, so the
correction cannot be confirmed.

**THE MEASUREMENT IS TRUE AND EVERY CONCLUSION THIS SPEC DREW FROM IT WAS
WRONG (round-3 I-2).** The earlier text read the 5-vs-4 as a broken numeric
parity, said D26 predated `mnemonic`, and put a "restate D26" item in P0's gate.
All three are false, and the cause is that the spec concluded from a measurement
without going and reading the rule it was measuring against.

**D26 is a SEMANTIC rule, not a shared integer.** Its normative statement
(`mnemonic-toolkit/docs/manual/src/40-cli-reference/42-md.md`): exit-5
`REPAIR_APPLIED` means a correction is *verified now* — a cross-chunk
reassembly or content-id check — *or verifiable-by-reassembly later*, and
"never 'an oracle verified it' standing alone"; exit-4 `VERIFY-ME` means a
bounded-distance substitution correction that spent the checksum's
error-detection budget and **has no self-oracle**.

**Under that rule `mnemonic`'s 4 CONFORMS**, and so does `ms`'s 4 — which this
section already calls "reasoned and load-bearing" without noticing it is the
same rule applied. A non-chunked single-string `md1` has no cross-chunk oracle,
so a substitution correction on it cannot be verified now. **It is `md repair`'s
unconditional 5 that is the outlier**, and this spec had the divergence pointed
at the wrong tool.

**The move does not change these cells.** A hidden `md`, `mk`, `ms` or `mt`
`repair` keeps its exit statuses, and its deprecation note never changes
them. `mnemonic repair --mt1` exits as `mt repair` does, because it runs `mt`'s code (a bearer string on argv excepted until `mt-argv-accept-warn` lands: `mnemonic` accepts it with a warning, `mt` refuses it with 8); for `md1`, `mk1` and `ms1` it keeps `mnemonic`'s own cells. The exit-code
spec's decision 6 states the shapes, and mnemonic-toolkit
`design/SPEC_repair_move.md` lists every remaining difference.

**D26 also named `mnemonic` from the start.** `md repair --help` says so in the
text this section quotes forty lines above: *"D26 cross-CLI parity with `ms
repair` / `mk repair` / `mnemonic repair`"*. `mt` had no `repair` verb when D26 was
written, so D26 never claimed five. `mt repair` was added 2026-11-28
(`SPEC_mt_v0_1.md` decision 1f) and takes decision 6's shapes of the
exit-code spec, with `mt`'s duplicate deviation recorded there.

**And the divergence is already filed, in the repo that owns the fix**:
`md-cli-non-chunked-single-string-repair-demote`, recorded in
`descriptor-mnemonic/design/FOLLOWUPS.md` and in the toolkit manual, with
`mnemonic-toolkit/design/SPEC_followup_toolkit_v0860_demote.md` beside it.
**This spec neither owns it nor re-opens it.** The P0 gate item that asked for a
restated D26 is removed: it would have re-litigated filed work in another
repository, on a reading of D26 that was wrong.

Two collisions this table makes visible and the one-sentence version hid:

- **`md encode` with no template exits 2**, colliding with clap's own 2 on the
  same binary.
- **`ms repair`'s 4 collides numerically with `me sysw pack`'s
  unplaceable-record 4**, and both are visible in the same `$?` in a pipeline.

**What this spec rules, and what it hands to the plan:**

- **This cycle renumbers no repair code**, because a plan that renumbers them
  silently changes what callers read. That is the whole of the rule, and it is
  all this spec is entitled to say.

  Two earlier versions of this bullet said more and were both wrong. The first
  declared the codes FROZEN on a parity it had not read. The second retracted
  the freeze on the grounds that the parity was measurably false — right about
  the measurement, wrong about the rule, since D26 governs SEMANTICS and
  `mnemonic`'s 4 conforms to it (see §6f above). **The observed 5-vs-4 is a
  known divergence in `md`, filed as
  `md-cli-non-chunked-single-string-repair-demote` in the repo that owns the
  fix.** Whether to freeze is that follow-up's business, not this spec's.
- **`mk`'s invalid-artifact 2 becomes 1**, converging on `md`/`ms`/`mt` and
  removing its collision with `md repair`'s atomic-fail 2. This is the only
  code this cycle changes.
- The clap-usage split (2 versus 64) is **recorded and not resolved here**. It
  is a clap convention difference, it breaks no pipeline measured, and
  normalising it would touch five CLIs for no safety gain. Filed with an owning
  phase, not folded into P0.
- **All four `mnemonic` cells are now measured** — usage 64, invalid-artifact
  1-or-2 by input shape, repair-applied 4, repair-uncorrectable 2 — so nothing
  here is left for the plan to fill. The invalid-artifact cell is the one to
  distrust: it was twice reported from **a `mnemonic` verb that does not exist**,
  whose 64 was clap's unrecognised-subcommand code rather than a decision the
  program made. (The verb is not named here on purpose — quoting a retracted
  string re-creates it, which is how this document has re-minted seven of them.) P0's gate re-runs it
  under `inspect`. A cell is marked, never guessed — and the verb it was taken
  from is named, because a number alone cannot show it came from a real command.

### 6g. `me sysw pack --expect <kinds>` — the C-1 contract

**The defect.** §10's acceptance form is a brace group of producers feeding one
`me sysw pack`. When *one* producer refuses, the group still exits 0, `pack`
still exits 0, and the operator gets a payload with a record silently missing.
Reproduced: identical pipelines differing only in whether `mt`'s input is valid
produced payloads of **1794 B and 102 B**, and **both exited 0**. (Both runs
were `{ ms encode --phrase <the all-abandon vector> --group-size 0; mt encode
--qr --in <hex> } | me sysw pack --no-passphrase --out <file>`, differing only
in whether `mt`'s input held the reference transaction or four junk bytes.
Stated because a payload size without its producers is the fourth number in
this document to have carried an implicit command.) `me sysw show`
gives no hint that a record was expected. Substitute `mk` for `mt` and the
missing record is a cosigner card — a backup the operator believes is complete
and that cannot restore the wallet.

**The defence exists and D1 steps around it.** `me` already closed the *total*
case: `: | me sysw pack` exits **2** with a message naming the mechanism exactly
— an empty input is what a failed upstream leaves behind, so it is refused
rather than packed into a container that holds nothing and still flashes. A
three-producer group guarantees the input is never empty, so that guard never
fires.

**Operator ruling, 2026-08-26.**

- **`me sysw pack` gains `--expect <kinds>`** — for example
  `--expect descriptor,cosigner,transaction`. `pack` refuses when a named kind
  is absent from the stream.
- **Keyed on KINDS, not counts, because a chunked set is N records and N is
  unpredictable.** Measured 2026-08-26, each with the invocation that produced
  it — a bare number is not a measurement:

  ```
  md encode --group-size 0 --from-policy 'pk(@0)' \
            --context segwitv0 --key '@0=<account xpub>'   -> 2 md1 strings
  mt encode --in <the corpus `even` vector's raw_hex>      -> 6 mt1 strings
  ```

  Two records for the simplest descriptor the compiler accepts, six for one
  small transaction, and neither number is predictable from the input. So
  `--expect 3` would be wrong more often than right.

  **Note the first command's SHAPE.** `md encode 'pk(@0)'` — a bare template
  argument — is REFUSED (`unsupported descriptor wrapper`); the count comes
  from the `--from-policy` compiler path with a concrete key. An earlier
  revision of this bullet quoted the number without the invocation and was
  therefore unverifiable, which is how it stood while being wrong about the
  command and citing an unnamed "reference transaction" for the second figure.
- **When `--expect` names a kind, an INCOMPLETE chunk set of that kind must
  REFUSE rather than warn.** Without this, C-1's smaller sibling survives.
  Reproduced during the fold: feeding `pack` 1 of a 2-chunk `mk1` set prints
  `me: record 0 … an md1/mk1 this tool could not decode; the device will treat
  it as a SECRET`, reports the record as unconfirmed, **writes the payload, and
  exits 0.**
- **`--expect` is OPT-IN, not required.** Requiring it would put ceremony back
  into the common single-record case, which is what this decision avoids.
- **Known and accepted limitation, stated plainly:** an operator who never
  passes `--expect` gets no protection. The only design that gives the property
  unconditionally is `pack` running the producers itself, which was considered
  and **rejected** because it makes `me` a program that invokes other programs.

**Implementation constraint the ruling's own wording gets wrong, and P0 must not
inherit (found during the fold; round 0 did not reach it).** The ruling is
stated as keying on classes `me` already computes, naming `Class::Md` and
`Class::Mk`. **Those variants do not exist.** `me`'s `Class` enum
(`crates/me-cli/src/sysw/record.rs:44`) has a **single `MdMk` variant** covering
both, alongside `Mnemonic`, `Codex32Secret`, `Passphrase`, `FreeText`,
`Descriptor`, `Mt`, `Tx`, `Address` and `Unknown`. `--expect descriptor,cosigner`
keyed on `Class` alone **cannot distinguish a descriptor card from a cosigner
card.**

The discriminant exists one level down and P0 uses it: `mdmk_unconfirmed`
already groups by `(hrp, chunk_set_id)` via `seal::record::chunk_key`, and
switches on the HRP character — `'d'` reassembles through `md_codec`, `'k'`
decodes through `mk_codec`. So:

- **`--expect`'s kind vocabulary resolves through the HRP for `md1`/`mk1`**, and
  through `Class` for everything else — **except that the kind `transaction` is
  satisfied by `Class::Mt` OR `Class::Tx`, and the plan must implement it that
  way.**

  **This is not a convenience; leaving it unbound breaks the spec whichever
  single class is chosen** (plan-draft C-1). `mt encode` emits `mt1` strings by
  default and a `tx:` record under `--qr` — two distinct variants for one
  operator intent. Bind it to `Tx` alone and the hand-engraving path, which §1,
  §3, §4 and §6a are all about, takes a false refusal. Bind it to `Mt` alone and
  §10's acceptance criterion — which uses `--qr`, and which this spec says must
  be RUN rather than reasoned about — becomes unsatisfiable.

  **The union is not toothless**, which is the obvious objection. C-1 exists to
  catch a producer that refused and left nothing behind; with neither class
  present, `--expect transaction` still refuses. What the union gives up is only
  the ability to insist on a particular *form* of transaction, which no operator
  has asked for and which §6g never claimed.

  **Left unstated, this is first detectable at P4** — after the vocabulary has
  shipped inside a released crate consumed by five CLIs.
- **`mdmk_unconfirmed` already computes the incomplete-set predicate** the third
  bullet needs. `--expect` escalates its report to a refusal for named kinds; it
  does not need a second walk, and a second walk would be a second thing to
  drift.
- The kind vocabulary must be **fixed and enumerated in the plan**, not invented
  per call site, and it must map onto exactly one of those two discriminants per
  kind.

### 6h. Remedy text must be executable

**Operator instruction, 2026-08-26: a message that tells the operator to clean
up must tell them HOW, with the exact command, at the step doing the telling.**
Telling someone to *"remove the line from your shell history"* says WHAT and not
HOW, and that phrasing is shipped today in `me`'s argv refusal.

The reference implementation is `me sysw pack`'s widened argv refusal, landed
2026-08-26. Every rule below is drawn from it or verified during the fold:

- **Name the command for the operator's shell.** The commands differ, and a
  generic paragraph is wrong for at least one shell. `bash`/`zsh` edit
  `$HISTFILE` in place; **`fish` does neither** — verified: fish 4.8.1 provides
  `history delete [--exact | --prefix | --contains]`, its history lives at
  `$XDG_DATA_HOME/fish/fish_history` rather than `$HISTFILE`, and that file is a
  two-line-per-entry `- cmd:` / `when:` format, so a stream edit that deletes
  matching lines would strip the command and leave an orphaned timestamp.
- **Match on the COMMAND NAME, never on the secret.** Anchoring the pattern on
  the material types it into history a **second** time. The message must say
  this, because it is the obvious wrong move. Verified working:
  `sed -i '/me sysw pack/d' "$HISTFILE"`.
- **Do not tell a zsh user to run the history builtin with `-d`.** Measured on
  zsh 5.9.2: `-d` is a **display** flag that prints timestamps, and the builtin
  rejects the invocation. Advising it would report success while purging
  nothing. `me`'s shipped text names this trap explicitly and this spec requires
  that.
- **Name the override at the point of refusal**, with the condition under which
  it is reasonable — a single-user air-gapped box or an amnesic Tails session.
- **A path inside a printed command is shell-quoted.** `me`'s `shell_word`
  (me-cli main.rs:1943) is the reference: a path that begins with `-` is
  printed as `./-…`; a path of plain characters (letters, digits and
  `_./,:@+-`) is then printed as it is; any other path is single-quoted, each
  `'` written as `'\''`; a path that is not UTF-8, or holds a control
  character or a backslash, is not printed, and the command shows a
  placeholder in words (`<the file you just wrote>`). `md`'s `sh_quote`
  (decompose.rs:123) single-quotes the same way but adds no `./`. Measured:
  `me`'s `re-print it with: me sysw show 'a b.bin'`, `'it'\''s.bin'`,
  `./-dash.bin` and `'x$HOME.bin'` each run as printed (rc 0).
- **The remedy must not forward-reference a channel that does not exist.**
  This rule was earned rather than imagined: `me`'s refusal did advise a
  secret-class operator to reach `ms encode` through a `--in` flag, and that
  flag does not exist — the binary exits 64. **It was fixed in `956eea3`,
  before this spec shipped**; `me` now advises `ms encode --phrase - <
  seed.txt`, which is `ms`'s actual stdin idiom and is verified to pipe into
  `me sysw pack`. **Stated forward, because the tree already satisfies it:**
  when P2 gives `ms` an `--in`, that line becomes the `--in` form — and not
  before. This rule is not licence to write the older advice back in.
- **NOT YET VERIFIED, and marked rather than specified:** an interactive shell
  holds history in memory and can rewrite the file on exit, so an in-place edit
  may be undone. A complete recipe has to address that. **No command for it is
  stated here because none has been verified**; P0 owes the measurement before
  it writes the sentence.

### 6i. Refusal taxonomy — posture versus correctness

**Recorded as a taxonomy. No behaviour follows from it.** The word "refuse" is
used in this codebase for two different reasons, and a future reader must not
merge them.

- **Environment posture** — the refusal depends on who can observe the machine.
  Material on argv; a world-readable stdout; `me`'s terminal gate.
- **Artifact correctness** — the refusal depends on the artifact being wrong or
  worthless, regardless of where it runs.

Measured in `mt`: `Refusal::new(` is constructed at **56** sites, naming **12**
distinct section-8 subsections of `SPEC_mt_v0_1` (written without the sigil —
see the note in §8a; a sigil here resolves against THIS document and goes green
against the wrong target). Exactly **two** of the twelve are posture — the argv
section and the world-readable-stdout section. The other ten are correctness:
not finalized, fee rate over the ceiling, a malformed input-value argument, a
`non_witness_utxo` that hashes wrong, an input that looks like base64 PSBT and
does not decode, inputs carrying no signature, an input absent from the UTXO
set, a satisfaction with no signature, a chunk count over the ceiling, and an
`ms1` string handed to a transaction tool.

**Why it matters here:** an air-gap or an amnesic session changes who can see
your machine. It does not make an unsigned transaction worth engraving. D3's
override is scoped to the posture pair and to nothing else.

### 6j. The script contract (stdin, stdout, file names)

**Ruled by the operator 2026-12-08:** *"The goal is to keep the commands
usable in shell scripts and pipes."* Scope: `ms`, `mk`, `md`, `mt`,
`mnemonic`, `mr`, `mr-sitting`, `me`. Exception: `mr`'s `--photo`/`--kit` and
its terminal-prompt `-` keep their meaning (J1). Each rule names its test; a
FIX document cites the rule number.

**Test fixtures** (public test vectors, signet; the tests below use these
names): `p.txt` holds the BIP-39 all-zero phrase (`abandon` ×11 `about`);
`ms1.txt` is `ms encode --phrase - < p.txt`, and `MS1="$(cat ms1.txt)"`;
`card.txt` is `mk encode --xpub <BIP-32 test vector 1 master xpub>
--origin-fingerprint 3442193e --origin-path m --policy-id-stub 00000000`;
`export PH="$(cat p.txt)"` (exported, as `@env:PH` reads the
environment), and `md.txt` is `mnemonic bundle --network signet --scheme
bip84 --slot '@0.phrase=@env:PH' 2>/dev/null | grep '^md1'`; `PW=TREZOR`;
`bundle` is the shell function `bundle() { mnemonic bundle --network
signet --scheme bip84 --slot '@0.phrase=@env:PH' "$@" 2>&1 >/dev/null; }`,
which prints stderr, where the `# fingerprint` line is (a verb that makes
a passphrase, J4); `restore` is `restore() { mnemonic restore --from
phrase=@env:PH --network signet "$@" 2>&1; }`, which prints stdout and
stderr together, the `master fingerprint:` line among them (a verb that
reads one, J4). A test that names `s`, `s5` or `s6` first runs `cp p.txt
<name>`, so its records are valid. A `me` row that gives `--no-passphrase`
gives `--no-payload-passphrase` once the passphrase convention's `me` unit
has renamed it (J12). Run the rows with the system `grep`: a wrapper that
skips binary-looking input prints no count on `me`'s stderr. Run them in
`bash` or `sh`, not `zsh`: zsh's MULTIOS sends stdout down the pipe as
well in `2>&1 >/dev/null |`, so a row that counts stderr lines also
counts stdout. "today" is
the installed release on 2026-12-08.

- **J1. `-` is stdin for every input-file flag and input positional.** A file
  named `-` is `./-`. Test: `printf '%s\n' "$MS1" | ms decode --in -` exits 0
  and prints the phrase (today rc 32, `error: failed to read --in -: No such
  file or directory (os error 2)`).
  `me sysw show` takes `-` as its FILE and reads the container from stdin. It
  also takes a boolean `--path-stdin` that reads the file NAME from stdin
  (ruled 2026-12-08). `--path-stdin` conflicts with FILE and with `-`. It
  reads all of stdin, splits it into lines at LF (a CR before the LF is
  removed) and drops empty lines. Exactly one line must remain; it is the
  name byte for byte (spaces kept, and a name `-` is the file named `-`: no
  flag parsing applies to it). No line left exits 2 with `--path-stdin read
  an empty file name.` More than one line left exits 2 with `--path-stdin
  reads one file name; stdin held <n> lines. Run one per name, for example:
  while IFS= read -r f; do printf '%s\n' "$f" | me sysw show --path-stdin;
  done` (each name stays byte for byte, a leading `-` and a name `-`
  included; `xargs` splits on blanks, and `xargs -d` is GNU only). An error
  names "the file named on stdin", never the path
  (J9). Test (`a.bin` is `me sysw pack --in p.txt --no-passphrase --out
  a.bin`): `printf './a.bin\n\n' | me sysw show --path-stdin` prints what `me
  sysw show ./a.bin` prints, and `me sysw show - < a.bin` prints the same
  (today rc 64, no such flag, and rc 32 `me: -: No such file or directory`).
  Per-tool rulings (architect-stdio-contract-1208 §C, adopted here so a FIX
  document needs nothing else): a flag that takes a file or a literal tests
  `-` before anything else (`md --verify-against`, `mr --seat-lines`); `-` is
  never "the same file" as an output (J8), so `md encode --in - --out -`
  runs; `mnemonic` keeps each `--X-stdin` as an alias of `--X-file -`, both
  through one reader (J3; echo off
  only for a passphrase), keeps `--decrypt-password-file -` as an
  alias of `--decrypt-password-stdin`, and accepts `--bsms-round1 -` when it
  is the only `-`; `mr --seeds-file -` skips the mode-600 check when stdin is
  a pipe (a pipe has no mode) and still conflicts with `--seeds -`. Two stdin
  readers in one command are J2: `ms derive`'s input with
  `--passphrase-stdin`, `md --from-mk1-file - --verify-against -`, `mk`, `md`
  and `mt` `decode - -` and `--in - -`, `mt --transaction -` with the strings
  on stdin, and `me sysw pack --in - -`.
- **J2. stdin is read at most once.** A second `-` in one command is refused
  with exit 64 before anything is read; a `--<x>-stdin` flag and a verb's
  default stdin read (no input named) are stdin readers too. Text: `<tool>:
  <place A> and <place B> both read stdin, and stdin can be read once. Give
  `-` to one of them and a file to the other.` Each place is a flag name,
  "the first/second positional", or "the input (stdin, as none is named)".
  Tests: `mk decode - - < card.txt` exits 64 (today rc 0); `printf '%s\n'
  "$MS1" | ms derive --passphrase-stdin 2>&1 >/dev/null | grep -c 'both read
  stdin, and stdin can be read once'` prints 1 (today 0: rc 64 with `ms`'s
  own text).
- **J3. A terminal on stdin gets one stderr line before the read.** Text
  (ruled 2026-12-08): `<tool>: reading <what> from stdin — end with Ctrl-D.
  (Or give it with <flag> FILE.)`, where <flag> is the flag that reads the
  same input from a file (`--in`, `--keys`, `--passphrase-file`, …); where
  that flag is `--in`, the line is the ruled text exactly. An input with no
  file flag (`ms encode --hex -`) ends the line after `Ctrl-D.`. What is typed is shown (ruled 2026-12-09: "A user must be able to see a seed they type anywhere and everywhere.
  Otherwise they will make a mistake."); only a passphrase is read with echo off. A
  passphrase read at a
  terminal prints the passphrase convention's `Passphrase:` label
  (2026-11-23) in place of this line. No refusal. Tests: `sleep 4 | timeout
  2 script -qfec 'ms decode' /dev/null | grep -c 'ms: reading .* from stdin
  — end with Ctrl-D'` prints 1 (today 0); `sleep 4 | timeout 2 script -qfec
  'mk encode --keys - --policy-id-stub 00000000' /dev/null | grep -c '(Or
  give it with --keys FILE.)'` prints 1 (today 0); `(sleep 1; printf
  'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'me sysw pack' /dev/null
  2>/dev/null | grep -c zzsecretzz` prints 1 (today 0; the same with `'ms
  decode'` prints 1, today 0), and so does the same with `'me seal --out
  sealx.bin'` in place of `'me sysw pack'` (today 1); `sleep 4 | timeout 2
  script -qfec 'ms derive
  --in ms1.txt --passphrase-stdin' /dev/null | grep -c 'from stdin — end
  with Ctrl-D'` prints 0 (passes today; today's label reads `Enter
  passphrase:`).
- **J4. Text input tolerates CRLF, blank lines and one leading UTF-8 BOM**
  wherever a BOM, a CR or a blank line cannot be part of a valid value
  (ms1/mk1/md1/mt1, phrases, hex, descriptors, `me` records). A verb reading
  one record says so when stdin holds more than one non-blank line, on
  success and on failure alike: `<tool>: stdin held <n> lines; <verb> reads
  one <thing> (its lines are joined)`. A passphrase is not a record: an inner
  line break in one follows the passphrase convention (2026-11-23).
  **A BIP-39 passphrase** (the unqualified "passphrase" of the passphrase
  convention, 2026-11-23, rule 1), and the SLIP-39 passphrase of `mnemonic
  slip39 split` and `mnemonic slip39 combine` (ruled 2026-12-08: "Same
  rule, also obeys password exact flag"), is read the same way from every
  channel:
  stdin (`--passphrase-stdin`, `--passphrase -`), `--passphrase-file`,
  `--passphrase @env:VAR`, a prompt at a terminal, and argv under
  `--allow-argv-secret` (ruled 2026-12-08: the same keystrokes always give
  the same wallet). In this order: (1) one trailing LF or CRLF is removed;
  (2) at each end, every U+FEFF, every U+0009 and every character whose NFKD
  form is exactly U+0020 (U+0020, U+00A0, U+2000 to U+200A, U+202F, U+205F,
  U+3000) is removed, in any order, judged on the characters as given,
  before NFKD, so a leading spacing accent such as U+00B4 (NFKD U+0020
  U+0301) is kept. For this step the passphrase is judged without any line
  end (LF or CRLF) still left at its end, so that a second one does not hide
  the space before it, and such line ends are put back after it; (3) NFKD is
  applied at derivation, as before, to a BIP-39 passphrase only (SLIP-39
  encrypts with the bytes as kept and applies no NFKD; today `mnemonic
  slip39 combine` gets two different
  secrets from a leading U+00B4 and a leading U+0020 U+0301). The
  characters between are kept exact. If (2) removed anything and something
  is left, the tool prints one stderr line and goes on (the exit code is the
  run's own): `<tool>: the passphrase from <source> began or ended with
  spaces, tabs or a byte-order mark; they were removed. If they are part of
  the passphrase, give --passphrase-exact; it then keeps them on every
  passphrase of this command.` If nothing is left (the passphrase
  held only spaces, tabs or a byte-order mark), the tool refuses before it
  derives anything, exit 8 (ruled 2026-12-08: a typed passphrase never
  silently becomes the empty one; 8 because `--passphrase-exact` would
  choose, exit-codes §3 test 5): `<tool>: the passphrase from <source> held
  only spaces, tabs or a byte-order mark. To use them as the passphrase,
  give --passphrase-exact; for no passphrase, <remedy>.` <remedy> is `leave
  out <flag>`, <flag> being the flag that named the source, as given
  (`--passphrase-stdin`, `--passphrase-file`, `--passphrase`), or `answer
  with an empty line` at a prompt. Two sources have no such flag: for `mr`'s
  per-seat `--passphrase <n>=-` the remedy is `leave out --passphrase <n>=-`
  with that seat's own `<n>` or letter as given (the other seats keep
  theirs), judged on the first of the two entries; for a `pass:` record of
  `me sysw pack` it is `remove the pass: line from the record`. `mr`'s
  `--passphrase-stdin <n>` and `--passphrase-file <n>=<path>` name a seed, so
  there <source> is the flag with its `<n>`, in backquotes and without the
  path, and <remedy> `leave out` and the same; at the prompt of `mr verify
  --hot-parent-passphrase yes` the remedy is ``give
  `--hot-parent-passphrase no` ``. `mnemonic xpub-search passphrase-of-xpub`
  needs a source, so there it is `give an empty value`, and on argv or from
  `@fd:N` `give --passphrase ""` (a descriptor that holds an empty value is
  refused as one that gave nothing). Elsewhere <source> is `stdin`, `the
  --passphrase-file file`, `environment variable <VAR>`, `descriptor <N>`
  (for `@fd:N`), `the prompt`, `the command line` or `the pass: record`. No
  line shows the passphrase, its
  length, or which characters were removed. The verbs that read a
  passphrase this way are `mnemonic restore`, `mnemonic verify-bundle`,
  `mnemonic verify-nonce`, `mnemonic slip39 combine`, `mnemonic xpub-search`
  (`path-of-xpub`, `account-of-descriptor`, `address-of-seed`,
  `passphrase-of-xpub`), `mr verify`, `mr member`, `mr address`, `mr export`,
  `mr child --check`, `mr-sitting verify`, `mr-sitting kit-seed` and
  `mr-sitting restore-sheet`; and `mr child`, with and without `--check`, at
  its question for a grown seed's own passphrase. A list of candidates
  (`--passphrase-candidates-file`) is no such channel: each line is tried
  exactly as it is, and when the line that matched begins or ends with such
  characters, a note says that every other command needs
  `--passphrase-exact` with it. A command that a tool prints, and that takes
  the passphrase of the run again, carries `--passphrase-exact` when that
  passphrase needs it, but for the general lines that also go on kit paper
  (such as the `mr child --check` lines of `mr create --root`), which are
  the same for every passphrase. `combine` strips the SLIP-39 passphrase by
  steps (1) and (2), prints the removal line, and refuses one that the strip
  leaves empty with the `held only` line, exit 8, so the passphrase that
  `mnemonic slip39 split` made is read back by the same rule. **A verb that
  makes or engraves a passphrase** (its output is a kit, a card, a plate, a
  share or a `pass:` record made with it: the passphrase convention's
  create/engrave scope, 2026-11-23) does not strip. The verbs are `mnemonic
  bundle`, `mnemonic slip39 split` (the SLIP-39 passphrase of its shares),
  `mnemonic derive-child` (its child words), `mnemonic silent-payment` (an
  address to be paid; both ignore the passphrase of an xprv or tprv and
  refuse nothing there), `mnemonic addresses` and `mnemonic convert` (on
  every output that uses the passphrase, `--to fingerprint` included), `ms
  derive` (an xpub to be built on), `me sysw pack` (a `pass:` record), `mr
  create`, `mr upgrade`, `mr root`, `mr child` (not `mr child --check`) and
  `mr-sitting`'s `sit`, `root` and `child`. `addresses` and `convert` are on
  this list because what they print is paid to or built on. If (2) would
  remove anything, the verb refuses before it makes anything, exit 8 (ruled
  2026-12-08: refuse, with a command-line override): `<tool>: the passphrase
  from <source> begins or ends with spaces, tabs or a byte-order mark, so it
  was not used. Remove them; or, if they are part of the passphrase, give
  --passphrase-exact, here and every time this passphrase is read.` If they
  would leave nothing, the `held only` line above is printed instead, with
  the same exit. At a prompt (`mr root`, `mr child`, `mr create --root -`)
  the same line is printed, and `mr` then exits 8. When `mnemonic bundle`,
  `mnemonic slip39 split`, `mr create`, `mr upgrade`, `mr root` or `mr
  child` (at the root's prompt, without `--check`) takes such a passphrase
  under `--passphrase-exact`, it prints one stderr note for it: that it
  begins or ends with such characters, to write that down with it, and that
  every command that reads it needs `--passphrase-exact`. On the refusal of
  such a passphrase `mr-sitting`'s `sit` asks again, and no flag can be typed
  at its prompt, so it prints its own line: `the passphrase begins or ends with spaces,
  tabs or a byte-order mark, so it was not used. If they are only a slip,
  type it again without them. If they are part of the passphrase, this
  sitting cannot take it: stop the sitting (Ctrl-C) and run the same command
  again with --passphrase-exact added after `mr-sitting sit`. The stop wipes
  the seeds made so far.` For one that holds nothing else, `begins or ends
  with` is `held only`, and `If they are only a slip, type it again without
  them.` is `Type your passphrase here.`, or, where the question allows no
  passphrase, `Type your passphrase here, or press Enter alone for none.`
  `--passphrase-exact` (a boolean on every verb that reads, makes or
  engraves a passphrase, `mnemonic slip39 split` and `mnemonic slip39
  combine` included; in `mr` and `mr-sitting`, for every passphrase of
  the command; `me sysw pack` gains it with the passphrase convention's
  `me` unit, which frees `--passphrase-*` for the BIP-39 passphrase, J12)
  skips step (2) and both refusals; step (1) and, for a BIP-39
  passphrase, NFKD still apply, and what is kept is used as given
  (2026-11-23: reading accepts any BIP-39 passphrase). On a making verb, the edge-space check runs
  before the printable ASCII limit. Without the override, an edge U+00A0
  gets the edge-space refusal and its usual exit status. With the override,
  the convention's create/engrave limit (1 to 100 printable ASCII
  characters, U+0020 to U+007E) still applies and has no override, so
  only an edge U+0020 gets through; for `mnemonic slip39 split` the
  character part of that limit is also SLIP-39's own rule (the passphrase
  "MUST be a string containing only printable ASCII characters (code
  points 32-126)"). One
  flag serves both kinds of verb because it means one thing, "these
  characters are the passphrase", and a passphrase made with an edge space
  then needs that same flag at every later step on the computer. The device
  and the GUI follow Brian's ruling of 2026-12-08: the SeedHammer keypad
  refuses an edge space when a passphrase is first made, with the `begins
  or ends with` line above and no override; a `pass:` record loaded on the
  device is taken as recorded (no strip, no refusal, no flag), so a record
  made under `--passphrase-exact` gives on the device the wallet it gives
  under `--passphrase-exact` on the computer; `mnemonic-gui` shows a
  checkbox, off by default, labelled `--passphrase-exact`, on every verb
  form that has the flag, and passes `--passphrase-exact` when it is
  ticked (its schema mirror gains the flag in the same change, and the
  mirror drift test covers it). The fork and `mnemonic-gui` each carry
  their own test row for this. Other secrets (the
  payload passphrase of `me sysw pack`, a BIP-38 passphrase, an Electrum
  file password, a wallet-file password, `ms hashlock`'s phrase) keep
  their bytes after step (1).
  Tests: `printf '\xef\xbb\xbf%s\n' "$MS1" | ms decode` exits 0 (today rc 2);
  `printf '%s\n%s\n' "$MS1" "$MS1" | ms decode 2>&1 >/dev/null | grep -c
  'stdin held 2 lines'` prints 1 (today 0). The passphrase rows set
  `RM='began or ended with spaces, tabs or a byte-order mark'`,
  `HO='held only spaces, tabs or a byte-order mark'` and `BE='begins or
  ends with spaces, tabs or a byte-order mark'`. Reading (`restore`):
  `printf '%s\n' "$PW" | restore --passphrase-stdin | grep -c 'master
  fingerprint: b4e3f5ed'` prints 1 (passes today); each of `printf
  '\xef\xbb\xbf%s \n' "$PW"`, `printf '%s\xc2\xa0\n' "$PW"` and `printf
  '\t%s\n' "$PW"` piped into `restore --passphrase-stdin | grep -c -e
  'master fingerprint: b4e3f5ed' -e "$RM"` prints 2 (today 0 each:
  fingerprints 0e21a4de, 1727e924 and 40d34803, no line); `PW2="$PW "
  restore --passphrase @env:PW2 | grep -c -e 'master fingerprint:
  b4e3f5ed' -e "$RM"` prints 2 (today 0: 1727e924); `printf '%s \n' "$PW"
  | restore --passphrase-stdin --passphrase-exact | grep -c -e 'master
  fingerprint: 1727e924' -e "$RM"` prints 1 (today 0: rc 64, no such
  flag); `printf '\xc2\xb4%s\n' "$PW" | restore --passphrase-stdin | grep
  -c -e 'master fingerprint: 92f9c96b' -e "$RM"` prints 1 (passes today;
  it guards the order); `printf '   \n' | restore --passphrase-stdin`
  exits 8 (today rc 0, fingerprint f7922428), and `printf '   \n' |
  restore --passphrase-stdin | grep -c "$HO"` prints 1 (today 0); `printf
  '   \n' | restore --passphrase-stdin --passphrase-exact | grep -c 'master
  fingerprint: f7922428'` prints 1 (today 0: rc 64). Making (`bundle`):
  `printf '%s\n' "$PW" | bundle --passphrase-stdin | grep -c '^#
  fingerprint: b4e3f5ed'` prints 1 (passes today); `printf '%s \n' "$PW" |
  bundle --passphrase-stdin` exits 8 (today rc 0, `# fingerprint:
  1727e924`), and `printf '%s \n' "$PW" | bundle --passphrase-stdin | grep
  -c "$BE"` prints 1 (today 0); `printf '%s \n' "$PW" | bundle
  --passphrase-stdin --passphrase-exact | grep -c '^# fingerprint:
  1727e924'` prints 1 (today 0: rc 64); `printf '%s \n' "$PW" | mnemonic
  slip39 split --from phrase=@env:PH --group-threshold 1 --group 2,2
  --passphrase-stdin >/dev/null` exits 8 (today rc 0); `printf
  '%s\npass:%s\n' "$PH" "$(printf '%s ' "$PW" | xxd -p -c 256)" > rec.txt;
  me sysw pack --in rec.txt --no-passphrase --out e.bin` exits 8 and
  writes no `e.bin` (today rc 0, `e.bin` written). SLIP-39 (`mnemonic
  slip39`, the same rule): the rows also set `export S1='duckling enlarge
  academic academic agency result length solution fridge kidney coal piece
  deal husband erode duke ajar critical decision keyboard'` (SLIP-39 test
  vector 1, trezor/python-shamir-mnemonic `vectors.json`: one share, master
  secret `bb54aac4b89dc868ba37d9cc21b2cece` under the vectors' passphrase
  `TREZOR`), `combine() { mnemonic slip39 combine --share @env:S1 "$@"
  2>&1; }`, which prints the secret and stderr together, and `s39split() {
  mnemonic slip39 split --from phrase=@env:PH --group-threshold 1 --group
  2,2 "$@"; }` (`split` refuses a 1-of-1 group). Reading (`combine`):
  `printf '%s\n' "$PW" | combine --passphrase-stdin | grep -c
  '^bb54aac4b89dc868ba37d9cc21b2cece$'` prints 1 (passes today: the
  vector); each of `printf '\xef\xbb\xbf%s \n' "$PW"`, `printf
  '%s\xc2\xa0\n' "$PW"` and `printf '\t%s\n' "$PW"` piped into `combine
  --passphrase-stdin | grep -c -e '^bb54aac4b89dc868ba37d9cc21b2cece$' -e
  "$RM"` prints 2, the removal line and the secret the vector was split
  with (today 0 each: secrets b9855f2f…, 706fe215… and 9de2cfd2…, no
  line); `PW2="$PW " combine --passphrase @env:PW2 | grep -c -e
  '^bb54aac4b89dc868ba37d9cc21b2cece$' -e "$RM"` prints 2 (today 0:
  973b47f1…); `printf '%s \n' "$PW" | combine --passphrase-stdin
  --passphrase-exact | grep -c -e '^973b47f132905be7baef615423fdc1a3$' -e
  "$RM"` prints 1 (today 0: rc 64, no such flag); `printf '   \n' |
  combine --passphrase-stdin` exits 8 (today rc 0, secret 422749f9…), and
  `printf '   \n' | combine --passphrase-stdin | grep -c "$HO"` prints 1
  (today 0); `printf '   \n' | combine --passphrase-stdin
  --passphrase-exact | grep -c '^422749f917d49e55cee9d1a9d1b3bf73$'` prints
  1 (today 0: rc 64). Making (`split`; the `mnemonic slip39 split` row
  above is the first): `printf '%s \n' "$PW" | s39split --passphrase-stdin
  2>&1 >/dev/null | grep -c "$BE"` prints 1 (today 0); `printf '%s \n'
  "$PW" | s39split --passphrase-stdin 2>/dev/null | wc -l` prints 0, no
  share made (today 2); `PW2="$PW " s39split --passphrase @env:PW2 2>&1
  >/dev/null | grep -c "$BE"` prints 1 (today 0); `printf '   \n' |
  s39split --passphrase-stdin 2>&1 >/dev/null | grep -c "$HO"` prints 1
  (today 0). The override on both verbs: after `printf '%s \n' "$PW" |
  s39split --passphrase-stdin --passphrase-exact > sx.txt; export
  SX1="$(sed -n 1p sx.txt)" SX2="$(sed -n 2p sx.txt)"`, `printf '%s \n'
  "$PW" | mnemonic slip39 combine --share @env:SX1 --share @env:SX2
  --passphrase-stdin --passphrase-exact 2>&1 | grep -c -e '^0\{32\}$' -e
  "$RM"` prints 1, the all-zero secret of `p.txt` and no removal line
  (today 0: `split` rc 64, no shares), and `printf '%s \n' "$PW" |
  mnemonic slip39 combine --share @env:SX1 --share @env:SX2
  --passphrase-stdin 2>&1 | grep -c -e '^0\{32\}$' -e "$RM"` prints 1, the
  removal line and another secret (today 0).
- **J5. stdout carries data only.** On any non-zero exit stdout is empty,
  except an exit with bit 16 (REPAIRED) or bit 4 (UNVERIFIED) set: a verb
  that used a corrected value, or could confirm only part of its result,
  prints its normal output and sets that bit (exit-codes decision 5, R6,
  and §3's UNVERIFIED row). A second exception, ruled 2026-11-25: the `mr
  create`/`upgrade` refusal preamble.
  Test in Bash. Each command must exit 2 and write zero bytes to stdout.

  ```bash
  set -o pipefail
  for tool in ms md mk mt; do
    if "$tool" decode "${tool}1qqqq" 2>/dev/null | wc -c; then
      exit 1
    else
      counts=("${PIPESTATUS[@]}")
    fi
    [[ ${counts[0]} == 2 && ${counts[1]} == 0 ]] || exit 1
  done
  ```

  Expect four lines of 0.
- **J6. `--out -` is stdout.** The parser maps `--out -` to "no `--out`", so
  stdout bytes, gates (§6e world-readable, terminal), every stderr line and
  the exit code are those of omitting `--out` (`me`'s card says `re-print it
  with: me sysw show <the file you just wrote>`, never `./-`). `--out -`
  with `--json` is refused with exit 64, judged from argv: `<tool>: --out -
  and --json both write to stdout; give --out FILE, or leave out --out.` A
  verb whose output is a secret it alone holds, so that it requires `--out
  FILE` (today `ms hashlock --random`, and `me seal`, whose UF2
never goes to stdout and whose existing text is clap's, so it says `me: seal needs --out FILE: the UF2 is never
written to stdout (--out - is stdout and does not count)`), refuses `--out -` with exit 64
  and its existing text, widened: `--random needs --out FILE: a preimage
  that reaches no file is data loss (--json and --out - are stdout and do
  not count)`. Tests: `ms encode --phrase - --out - < p.txt | wc -c` equals
  the run without `--out` and no file `-` is created (today 0 against 51);
  `cp p.txt s6; me sysw pack --in s6 --no-passphrase --out - 2>&1 >/dev/null
  | grep -c 're-print it with: me sysw show <the file you just wrote>'`
  prints 1, as omitting `--out` does (today 0: the line names `./-`); `ms
  encode --phrase - --json
  --out - < p.txt` exits 64 (today rc 0); `ms hashlock --kind sha256
  --random --out -` exits 64 (today rc 0). Each of these four writes a file
  `./-` today; run `rm -f ./-` before each row, since the `ms hashlock` row
  finds the `./-` an earlier row left and exits 8 (not 0) today.
- **J7. Output failure codes follow exit-codes R8.** EPIPE keeps the verb's
  code. A closed stdout or a full disk adds 32 with `<tool>: cannot write the
  output: <os error>.` A verb that writes nothing to stdout does not probe
  it. Test: `md decode $(cat md.txt) >&-` exits 32, and `md decode md1qqqq
  >&-` exits 2 (both pass today).
- **J8. A file the tool writes is new unless `--replace` is given.** Ruled by
  the operator 2026-12-13: *"yes overwrite must be confirmed with --replace for
  all constellation"*. This replaces the 2026-08-26 and 2026-11-23 rule that
  `--out` overwrites. It binds every flag of a §6j tool that names a file the
  tool writes (`--out`, `--json-out`, `--manifest`, `--heir-file`), and the
  `--out DIR` of `gen-man` and `vectors`.
  *Writing.* A file is written 0600 through mnemonic-io-lib: without
  `--replace` by `write_private_new` (a temporary file, then a link that
  cannot replace), with `--replace` by `write_private` (a temporary file, then
  a rename). A failure leaves an existing file untouched. `mr` does not use
  io-lib: `mr export --heir-file` keeps `write_heir` (its `Create` plan
  publishes without replacing, and its `Replace` plan runs only under
  `--replace`) and its refusal of a file another user owns. It applies the
  same *What exists* classes.
  *What exists.* io-lib `existing` decides, the same in every tool. A stream
  never exists: `--out -` (J6), a standard-stream alias (`/dev/stdout`,
  `/dev/stderr`, `/dev/fd/N`, `/proc/self/fd/N`), a FIFO, or a character
  device such as `/dev/null`, named directly or through symbolic links. It is
  written into, with no `--replace` and no `replaced` line; a verb that
  refuses a stream name keeps that refusal. A stream another user could read
  is not written: a FIFO named by path that another user owns, this user's
  FIFO whose mode gives group or other any bit, and a character device neither
  this user nor root owns other than `/dev/null` (another user's terminal),
  named directly or through symbolic links, because whoever reads it would get
  the output: io-lib refuses each before any byte, a write failure (exit 32),
  and `mr` keeps its refusal of another user's file. A descriptor
  (`--out -`, `/dev/stdout`, `/dev/fd/N`) is written by io-lib whoever owns its
  file; `mr` refuses one that names another user's FIFO. `-` given to `--json-out`,
  `--manifest` or `--heir-file` is the file `./-`, as today, and follows the
  FILE rules. A directory, a socket or a symbolic-link loop at a FILE
  name is a write failure, exit 32. Anything else at the name exists: a
  regular file, a hard link, a block device, a symbolic link to one of them,
  and a dangling symbolic link.
  *Refusal.* An existing FILE without `--replace` is refused with exit 8
  before any input is read: `<p>the <flag> file already exists; <tool> <verb>
  will not overwrite it (choose another file, or add --replace to overwrite
  it)`. `<p>` is `error: ` in `ms`, `mk`, `mnemonic` and `mr`, `md: ` in `md`,
  `me: ` in `me`, and `mt <verb>: REFUSED — ` in `mt` (no section number).
  `<flag>` names the file as J9 does; `<tool> <verb>` is
  the command as the tool's usage line names it (`ms encode`, `mnemonic
  seed-xor combine`, `me sysw pack`, and `me` alone for its default verb). A
  file that appears between this check and the write gets the same line and
  exit, and nothing is written.
  *`--replace`.* A boolean on every verb with such an output, except those
  under *Never replaced*; it covers every output of the command. A symbolic
  link stays a link and its target is replaced; a hard link is replaced at the
  given name only. Replacing prints one stderr line, `<tool>: replaced <path>`
  (the path as given, quoted as §6h quotes a path), before the verb's own
  success lines (`mnemonic` and `mt` print it after them, because their write
  follows them), and exits 0. With nothing at the
  name, `--replace` writes a new file and prints no `replaced` line.
  In `me sysw pack`, the card starts with `sealing:` and `strength:` before
  the write. The replacement notice follows those two lines.
  `--replace` without the output flag, or with `--out -`, exits 64, judged
  from argv: `<p>--replace requires <flag> FILE`. A directory verb whose
  `--out` has a default (`md vectors`, default `./vectors`) applies `--replace`
  to that default, and `--replace` alone is not a usage error there. On the
  other directory verbs (`--out` required, or optional with no default as in
  `mk vectors`, where `--replace` alone exits 64 and stdout is the default) the
  64 text is `<p>--replace requires --out DIR`. On a FILE output its help:
  `Permit replacing an existing <flag> FILE, including the target of a symlink.
  Check what FILE holds first: the old contents are gone.` The output flag's
  help says `An existing FILE or symlink is refused (exit 8) unless --replace
  is given.` where it said the flag overwrites. `mr create --replace <@i>`
  (a seat list) keeps its meaning; `mr export --replace` is this boolean.
  *Order.* The argv guard (§6d; in `ms` it runs before the parser, so its 8 comes before
  any 64) → usage checks (64, the `--replace` checks among them) → the verb's stream refusal, where it has one (8) → the same
  file as an input (8) → an existing output without `--replace` (8) → read
  the input → work → write → the `replaced` line → the rest. The same-file
  refusal holds with or without `--replace`: an output that is the same file
  as an input (after following links) is refused with exit 8 before reading
  (exit-codes §3 test 5); `--out -` is never the same file as an input.
  Standard input is not compared with the output, except where a verb's spec
  says so. `ms` (encode, split, repair, hashlock, decode and combine) and
  `mnemonic repair --ms1` (Unix) refuse an `--out` that is the same
  file as the standard input they read, with exit 8, with or without
  `--replace` (SPEC_daybreak_ms1 §1.1 DP5), and `mt repair`
  keeps refusing an `--out` that is the same file as the stdin it reads (`-`,
  `--in -` or by default) with exit 8 (SPEC_mt decision 1f): the typed record
  of the damaged plates is the evidence if a correction was wrong.
  *Never replaced.* An output drawn from fresh randomness cannot be made
  again, so nothing replaces it: `ms split --out`, `ms hashlock --random
  --out`, and the `--json-out` of `mnemonic seed-xor split` and `mnemonic
  slip39 split`. Any entry at the name is refused, a stream included, with
  exit 8 and the text `<p>the <flag> file already exists; a new share set
  will not overwrite it (choose another file, or move the old one first)` (`a
  --random preimage` for `ms hashlock --random`). `ms split` and the two
  `mnemonic` verbs have no `--replace`; `ms hashlock --random --replace` exits
  64: `error: --random never permits --replace: a random preimage cannot be
  re-made, so ms never overwrites a file with it. Give --out a new name.`
  `mnemonic convert --phrase-out-dir` never replaces the seed file it names:
  the same words already there are "already saved" (exit 0), anything else is
  refused (exit 8), its texts unchanged; it has no `--replace`.
  *Directories.* `gen-man --out DIR` (`md`, `mk`, `ms`, `mnemonic`) and
  `vectors --out DIR` (`md`, `mk`, `mr`) list the files they would write
  before writing any. If any of them exists and `--replace` is not given:
  exit 8, `<p>the --out directory already holds <n> of the files <tool> <verb>
  writes (first: <name>); nothing was written (choose another directory, or
  add --replace to overwrite them)`. With `--replace` they are replaced, and
  one stderr line says `<tool>: replaced 1 file in <path>` for one file or
  `<tool>: replaced <n> files in <path>` for more than one. Other files in
  DIR are left alone. `<name>` is the first conflicting basename in
  bytewise ascending order. Check all planned names before writing: an
  entry that cannot be written as a regular output (for example, a
  directory at a planned filename) takes precedence over collisions
  with regular files. Report the write failure (32) before writing any
  file, even with `--replace`. A later I/O failure can still leave
  partial output. Keep the existing public-file creation policy (including
  the caller's umask) and preserve permission bits on replacement.
  This rule does not turn public output into secret-mode output.
  `<n>` counts the files that existed before the run. When `<n>` is 0, no
  `replaced` line is printed. On `gen-man` and `vectors` the `--replace` help
  is `Permit replacing files in DIR that have the names this command writes.
  Other files in DIR are left alone.` in place of the FILE text above, and the
  `--out DIR` help adds `If DIR already holds a file this command writes,
  nothing is written (exit 8) unless --replace is given.` in place of the FILE
  sentence above. `me
  bundle --preview DIR` keeps refusing a directory that holds any plate file
  (exit 8, its text unchanged), with or without `--replace`: plates from an
  earlier run must not mix into this manifest. `mr-sitting practice --dir`
  keeps refusing a folder that holds any of its files (exit 8). The
  `me-preview` sidecar (`me-preview render --format svg --out FILE`, a Go
  program that keeps its own exit codes) only creates files and has no
  `--replace`: an entry at FILE (a file, or a link of any kind) is refused
  with exit 1 and `me-preview: --out FILE already exists; me-preview writes
  new files only`, and the entry is untouched (it is the one exception to exit
  8 above); `--out -` stays stdout.
  Tests (today = the installed release on 2026-12-13): `printf old > r.txt;
  ms encode --phrase - --out r.txt < p.txt` exits 8 and `r.txt` holds `old`
  (today rc 0, and `r.txt` holds the ms1); `printf old > r.txt; ms encode
  --phrase - --replace --out r.txt < p.txt 2>&1 >/dev/null | grep -c '^ms:
  replaced r.txt$'` prints 1 (today 0: rc 64, no such flag); `ln -s
  nowhere.txt d.txt; ms encode --phrase - --out d.txt < p.txt` exits 8 and no
  `nowhere.txt` is made (today rc 0, and it is made); `ms encode --phrase -
  --out /dev/null < p.txt` exits 0 (today rc 32, `ms: cannot write the
  output: /dev/null: Operation not permitted (os error 1)`); `mkfifo -m 600 f;
  cat f > got.txt & ms encode --phrase - --out f < p.txt; wait; grep -c '^ms1'
  got.txt` prints 1 (passes today); `ms encode --phrase - --replace < p.txt
  2>&1 >/dev/null | grep -c -- '--replace requires --out FILE'` prints 1
  (today 0: rc 64, no such flag); `cp p.txt s; me sysw pack --in s
  --no-passphrase --replace --out s` exits 8 and `s` is unchanged (today rc
  64, no such flag); `cp p.txt s6; printf old > o.bin; me sysw pack --in s6
  --no-passphrase --out o.bin` exits 8 (today rc 0, `o.bin` replaced);
  `printf old > w.txt; restore --out w.txt` exits 8 and `w.txt` holds `old`
  (today rc 64: the installed release names the flag `--output`, which exits
  32); `printf old > s.json; mnemonic seed-xor split --from phrase=@env:PH
  --shares 2 --json-out s.json` exits 8 and `s.json` holds `old` (today rc
  32); `printf x > ex.txt; ms hashlock --kind sha256 --random --out ex.txt`
  exits 8 and `ex.txt` still holds `x` (passes today); `ms hashlock --kind
  sha256 --random --replace --out z.txt 2>&1 >/dev/null | grep -c 'never
  permits --replace'` prints 1 and no `z.txt` is made (today 0: rc 64, no
  such flag); `mkdir m; ms gen-man --out m; ms gen-man --out m` exits 8 at the
  second run (today rc 0), and `ms gen-man --out m --replace` then exits 0
  (today rc 64); `ms encode --phrase - --replace --out n.txt < p.txt
  2>&1 >/dev/null | grep -c replaced` prints 0, and `head -c 3 n.txt` prints
  `ms1` (today: rc 64, no such flag, and no `n.txt`);
  `ms encode --phrase - --replace --out /dev/null < p.txt 2>notice.txt`
  must exit 0 and `grep -c replaced notice.txt` must print 0 (the count
  alone also passes when the command exits 64); `mk vectors --replace 2>&1
  >/dev/null | grep -c -- '--replace requires --out DIR'` prints 1 (today 0:
  rc 64, `unexpected argument`).
- **J9. An error names a file by its flag and never prints file contents.**
  Form: `the --in file`, `the --keys file`, `the file named on stdin`, and for
  a positional `the FILE argument` (`the first/second FILE argument` where a
  verb takes several). The path appears only in a success line or in a
  printed command that must run (clap echo rulings 2026-12-08: coordinator
  `agent-reports/architect-me-clap-echo-1208.md` and
  `agent-reports/architect-tools-clap-echo-1208.md`). Test: `md decode --in
  /nonexistent 2>&1 | grep -c /nonexistent` prints 0 (today 1); `me sysw
  show /nonexistent 2>&1 | grep -c
  /nonexistent` prints 0 (today 1: `me: /nonexistent: No such file or
  directory (os error 2)`). The `md decompose` row runs on `p.txt`, so the
  phrase is in the file: `md decompose --in p.txt 2>&1 | grep -c abandon`
  prints 0 (today 1: the error quotes the whole phrase).
- **J10. A printed command quotes paths per §6h.** A clap leading-dash error
  keeps a remedy: `a value that begins with '-' is read as a flag; write it as
  <flag>=VALUE or ./VALUE`, <flag> being the flag the value was given to; for
  a positional the remedy ends `write it as ./VALUE`. VALUE is printed as the
  word VALUE, never the value (§6d). Tests: `ms decode --in -lead.txt 2>&1 |
  grep -c '\./'` prints 1 (today 0); `mk encode --keys -k.txt
  --policy-id-stub 00000000 2>&1 | grep -c -- '--keys=VALUE or ./VALUE'`
  prints 1 (today 0, rc 64 `unexpected argument '-k' found`).
- **J11. Exit classes are those of SPEC_constellation_exit_codes §3** and do
  not depend on whether stdin or stdout is a terminal (R7). Test, each off a
  terminal: `ms decode --bogus` exits 64, `ms decode --in /nonexistent` 32,
  `ms decode ms1qqqq` 2, `ms verify --in ms1.txt --phrase "zoo zoo zoo zoo zoo
  zoo zoo zoo zoo zoo zoo wrong" --allow-argv-secret` 1, and the same without
  `--allow-argv-secret` 8 (all pass today).
- **J12. Every prompt has a file form and a stdin form, and fails at once
  without a terminal.** Exit 32 (exit-codes §3 test 2, a missing device):
  `<tool>: <prompt> needs a terminal; give --<x>-file FILE or --<x>-stdin.`
  The line names only forms the verb has (§6h); a verb that lacks one gains
  it in the same change as this line. `me sysw pack`'s payload passphrase
  (`--passphrase-ask` today) gains `--payload-passphrase-file FILE` and
  `--payload-passphrase-stdin` with the passphrase convention's `me` unit
  (2026-11-23, which renames the payload flags `--payload-passphrase-*`); the
  stdin form is J2's second reader when the records also come from stdin. A
  prompt label goes to stderr only when stdin is a terminal. Test: `cp p.txt
  s5; setsid -w me sysw pack --in s5 --out o5.bin --payload-passphrase-ask
  </dev/null 2>&1 | grep -c -- '--payload-passphrase-file FILE'` prints 1
  (today 0), and the same without the pipe exits 32 (today rc 64: the flag
  is `--passphrase-ask` until the convention's `me` unit renames it, and
  the remedy ships with that unit; with `--passphrase-ask` today, rc 32,
  `me: reading the passphrase: No such device or address (os error 6)`
  and no remedy).
- **J13. Colour and env vars never change stdout.** No ANSI off a terminal
  unless CLICOLOR_FORCE is set; NO_COLOR is honoured. Env vars select helpers
  and threads only. Test: `CLICOLOR_FORCE=1 ms decode < ms1.txt 2>/dev/null
  | od -An -c | grep -c 033` prints 0 (passes today).

## 7. Phasing

| phase | content | gate |
| --- | --- | --- |
| **P0** | the shared crate: `--in`/`--out`/`-`, argv guard with pre-parser ordering, write gate, exit codes, remedy text per §6h (**from `me` ALONE — `mt`'s zsh branch is superseded, §6d**), **and `me sysw pack --expect` in full — the kind vocabulary, the flag, and §6g's refusal on an incomplete chunk set of a named kind (I-6)**. Extracted FROM `me`; `mt`'s purge text is NOT a source. Plus the distribution mechanism below. | its own tests + an R0 round closing 0C/0I + **§5b's invariant asserted: `encode`, `decode`, `verify` and `inspect` all present on `md`, `mk`, `ms` and `mt` (16 checks; verified passing 2026-08-26)** + **§6f's `mnemonic` invalid-artifact cell re-measured under a verb that EXISTS — `inspect`, not `decode` (I-3)** + the in-memory-history question of §6h measured + **`--expect descriptor,transaction` REFUSES a stream missing a transaction, and REFUSES an incomplete `md1` set, both asserted** |
| **P1** | `mt` adopts the crate, and gains `--out` (§6b), `--allow-argv-secret` (§6d), **and `-` on `decode`, `verify` and `inspect` — F-250 fixed `encode` ALONE, and the other three still exit 2 (I-3)**. | `mt`'s 237 tests pass, **with the diff to them enumerated and each edit justified by a named §6 ruling** + **`mt decode -`, `mt verify -` and `mt inspect -` each read stdin at exit 0** |
| **P2** | `ms` FIRST `--in` on all eight verbs, THEN the argv refusal, THEN the 0600 `--out`, **THEN `--group-size 0` as the stdout default and the whitespace-only separator (I-1) — §3's decisive measurement is `ms`'s and belonged to no phase**. Plus this repo's journey drivers. **Highest safety value; do it before the cosmetic work.** | round-trip vectors; **`ms encode --phrase <a BIP-39 phrase>` REFUSES for the argv reason and `--allow-argv-secret` proceeds (I-5)**; **`ms encode --in <file>` piped into `me sysw pack` runs with NO flags and exits 0 (I-1)**; the 18 argv call sites migrated; `me`'s remedy text still naming only channels that exist |
| **P3** | `md`, `mk` header off stdout, grouping to stderr, `--in`/`--out`, **and `mk`'s invalid-artifact 2 → 1, which §6f calls the only code this cycle changes and which no phase owned (I-4)**. Plus `mnemonic`'s grouping surface AND its argv refusal across all five of its secret-material channels (`bundle`, `convert`, `derive-child`, `restore --passphrase`, `electrum-decrypt --decrypt-password`), and the GUI mirror. Plus golden regeneration. | `md encode` into `me sysw pack` runs with **no flags and no grep, on a CHUNKING policy**; **`mk` on an invalid artifact exits 1, and `mk encode` piped into `me sysw pack` runs with no flags**; `mnemonic-gui`'s schema mirror regenerated; the 7 goldens regenerated; **`mnemonic`'s refusal keyed on its EXISTING `is_argv_secret_bearing` predicate (not a second implementation), with the five named channels asserted as spot checks** |
| **P4** | **DEFERRED UNTIL AFTER RELEASE — operator ruling 2026-08-27.** the operator journey: several inputs of different kinds, one payload, `--expect` engaged. **`--expect` is BUILT in P0; P4 exercises it**, so nothing P0..P3 ships depends on P4 having run. | a captured journey that regenerates, and that FAILS when one producer is made to refuse |

**P4 IS DEFERRED UNTIL AFTER RELEASE (operator ruling 2026-08-27), AND THE ONE
CONSEQUENCE IS NAMED HERE RATHER THAN DISCOVERED LATER.** The cycle therefore
ships on P0..P3, each of which carries its own gates, its own R0 GREEN and its
own CI. What it does **not** carry is P4's end-to-end assertion — *several
producers, one payload, `--expect` engaged* — so **the release is validated
per-tool and not across the seam where the tools meet.**

That is a real gap and a defensible one. Every individual guarantee is gated;
what is untested is their composition, and the composition is exactly where a
journey walk has historically found what correctness review could not. So the
deferral trades a known class of finding for schedule, deliberately.

**`--expect` still ships in P0 and is exercised by P0's own tests** — it is not
untested code, merely code whose *operator-level* journey has not been walked.
The `mk` branch measured one half of that seam already: `mk encode --from-md1-set`
into `me sysw pack --expect descriptor,cosigner --out` exits 0 with a 589-byte
payload once `md`'s header row lands. So the seam is known to close; what is
deferred is capturing it as a regenerating journey that fails on a made-to-refuse
producer.

**P4 becomes due immediately after release**, not "eventually" — it is the first
post-release item, and its owning phase in `FOLLOWUPS.md` is recorded that way.


**`mnemonic` CONFORMS; it does not invent (architect ruling, 2026-08-26).**
`mnemonic-toolkit` already ships an argv-secret subsystem — `secret_taxonomy`,
`secret_advisory::secret_in_argv_warning`, and a `NodeType::is_argv_secret_bearing`
predicate with a lockstep parity test. **P3 keys `mnemonic`'s refusal off that
existing predicate rather than building a second one**, which would be exactly
the drift D5 exists to prevent.

**The "five channels" figure below is a floor, not the boundary.** Measured
2026-08-26:

```
cd mnemonic-toolkit
git ls-files '*.rs' | xargs grep -l 'secret_in_argv_warning' | wc -l          # 26 files
git ls-files '*.rs' | xargs grep -c 'secret_in_argv_warning' \
  | grep -v ':0' | awk -F: '{s+=$2} END{print s}'                             # 86 references
```

**Two commands, not one, and both scoped by `git ls-files`** — a plain
`grep -rl` over the checkout descends into `target/` and prints **48**, and
`-l` lists files so it cannot produce a reference count at all. The numbers were
right and the command beside them was not, which is the same defect this
document has now shipped five times.

(The architect's own sweep reported 21 files / 66 references — a narrower scope;
both are far above five, which is the point, and the command is given so the
number can be re-derived rather than believed.) **The five named channels are
ASSERTIONS in P3's gate, not the sweep boundary**: the boundary is the
predicate. A phase that satisfies only the five has done a fraction of the work.

**On `mnemonic`'s argv surface (round-1 B4).** The fold widened this spec from
four CLIs to five and ruled the override name uniform across all of them — then
gave `mnemonic` only its *grouping* work, leaving its argv exposure with no
owning phase at all. That is the same defect as the one round 0 raised for the
golden files, re-introduced for the tool the fold had just added.

**Five channels carry secret material**, and each is a place a seed phrase or a
decryption password reaches argv: `bundle`, `convert`, `derive-child`,
`restore --passphrase`, and `electrum-decrypt --decrypt-password`. They are
named in P3's row rather than left to "the `mnemonic` work", because a phase
item that does not enumerate its sites is one a later reader satisfies by doing
less.

**P2 before P3 is deliberate**: the seed-phrase-on-argv hole is the finding with
funds behind it; the grouped default is a usability defect.

**P0 — the distribution mechanism, RULED in §5a (crates.io, `0.1.0`, published
when P0 closes GREEN). This section is the reasoning behind that ruling, not an
open question (I-5, B-3).** D5's
crate becomes a cross-repo dependency that must be released or re-pinned before
any of P1/P2/P3 can consume a change to it. The constellation already uses
**both** mechanisms and they are not interchangeable:

- **crates.io version deps.** `me-cli` takes `md-codec = "0.42"`,
  `mk-codec = "0.4"`, `ms-codec = "0.7"`.
- **A git-rev pin.** `me-cli` takes `mt-codec` from a GitHub rev, and the
  Cargo.toml comment says why in as many words: a path dep does not resolve in a
  fresh CI checkout, and a rev pin keeps `cargo publish` **deferred**, because
  publishing is irreversible and pinning is not.

An earlier draft cited `mt-codec` as the precedent for D5. It is a real
precedent for *consuming a crate across repos* and the **opposite** of what D5
needs for *shipping a change to all six consumers* — the rev pin exists
precisely to avoid a release step, and D5 needs one. (**Six**, matching D5 and
§5a: the four encoders, `me`, and the toolkit. Earlier revisions of this document
said four here and five there while §5a said six — the count has now been wrong
in three different places, so it is enumerated at D5 rather than totalled.)
**§5a names the mechanism; P0 implements it.** Two further facts P0 must absorb:

- **The code being extracted is not in a library.** `write_private` is at
  `crates/me-cli/src/main.rs` (line 856 at the time of writing — a line number
  in a file this cycle keeps editing is a fact with a short shelf life; grep for
  the name), inside a **binary** crate, not exported by
  `me`'s `lib.rs`. It is tested through the binary's integration tests, not
  through an API. Extraction is fresh work with no existing consumers holding it
  steady.
- **Cadences and versions are already independent:** `md-cli` 0.13.0, `mk-cli`
  0.13.0, `ms-cli` 0.16.0, `mt-cli` 0.1.0, `me` 0.7.0.
- **A `path =` scheme would be ambiguous for `mnemonic-transaction`, which
  currently exists at two locations (N-1).** Verified: the checkout is at
  `/scratch/code/shibboleth/mnemonic-transaction` and a **git worktree** of it
  sits at `/scratch/code/shibboleth/_work/p3b/mnemonic-transaction` — the
  worktree's common git dir resolves back to the checkout's `.git`. From
  `me-cli` those are two different relative paths for one repo, and the worktree
  is transient. This is a further argument against `path =` on top of the
  fresh-checkout argument the existing Cargo.toml already records.
- **ROUND 3 CAUGHT THIS SPEC DOING THE THING THAT PARAGRAPH WARNS ABOUT (I-1).**
  Every `mnemonic-transaction` fact here — the test count, the refusal-site
  count, two `main.rs` line citations, and a reproduction using `--qr` — was
  measured in that transient worktree, on a branch merged nowhere. On `main` at
  the time, `--qr` did not exist, `#[test]` counted **212** and `Refusal::new(`
  **53**. A document that calls a tree transient and then measures it is citing
  something no other reader can see.

  **Resolved at the root, not by editing citations.** The work was
  fast-forwarded onto `main` (`95ef842..cf17591`, 8 commits) and re-measured
  there: **237 tests pass, 237 `#[test]`, 56 `Refusal::new(`, `--qr` present.**
  Every figure in this spec now comes from `main`. Editing the numbers to match
  the worktree would have made the spec internally consistent and still
  unreproducible.

**Mixed states are ACCEPTABLE and are stated so rather than left to be
discovered.** A constellation where `ms` has the argv guard and `md` does not is
an unavoidable intermediate given the phase order, and it is safe: the guard is
per-tool and per-class, and the tools that lag are the watch-only ones §4 carves
out anyway.

**P1's gate, corrected (I-2).** *"`mt`'s suite unchanged"* is unsatisfiable and,
as a gate, would be met by weakening §6 rather than by proving the port — three
parts of §6 change `mt` regardless of the crate's correctness: `--out` (§6b),
`--allow-argv-secret` (§6d), and the refusal text those imply. The count is
right — `grep -rc "#\[test\]"` over `mnemonic-transaction/crates` totals
**237** on `main`, re-run after the merge — but the gate is now *enumerate the diff and
justify each edit*.

**P1 remains the least risk, for the reason the earlier draft gave badly.** `mt`
needs **zero** test changes for D3, D4 and §6c — it already implements all
three.

*(An earlier revision closed this paragraph by calling `mt`'s diff confined to
those two rulings. **The fold that added P1's third item falsified that sentence
one paragraph above it** and left it standing — the exact incomplete-propagation
shape this cycle keeps hitting, caught by `scripts/fold-propagation-check.sh`
rather than by re-reading. P1 also owns `-` on `decode`, `verify` and `inspect`,
which F-250 did not fix, so the diff is three items, not two.)*

**P2 owns this repo's journey drivers, and that ordering was a latent blocker
(I-10).** `mnemonic-engrave`'s own committed drivers shell out to `ms` with the
seed on argv: **18 call sites across 7 scripts** under `design/journeys/` —
`transcript.sh`, `transcript_hashvault.sh`, `transcript_pathological.sh`,
`transcript_tr_pathological.sh`, `derive-rcw-keys.sh`,
`derive-pathological-keys.sh`, `derive-hashvault-keys.sh`. D3 lands in P2, two
phases before P4's *"a captured journey that regenerates"*, and breaks every one
of them. **Either P2 carries the migration or P4's gate is unsatisfiable when it
is reached.** P2 carries it.

**P3 owns the golden regeneration, and the count is smaller than round 0
reported.** I-10 gives 12 files carrying `chunk-set-id:`, including generated
HTML under `design/journeys/out/`. Measured during the fold: **`design/journeys/out/`
is not tracked** — `git ls-files design/journeys/out` returns nothing — so those
are build products that regenerate themselves. **7 tracked files** under
`design/journeys/` carry the line (5 transcripts and 2 drivers), and **P3 owns
exactly those 7** — they are the ones a regeneration changes.

**The wider count across `design/` is deliberately not pinned.** It has been
written as 28, reported as 29 by round 1, and measured as 30 by the controller,
all correctly at the moment each was taken: every new document that *discusses*
the header increments it, and this spec and its own review reports are three of
them. A self-referential count is a fact with a shelf life measured in commits.
The actionable number is 7; the rest are prose about the format and are a
documentation sweep whose size is whatever this prints at the time anyone
asks. The command is written out rather than its output, because the
previous revision replaced a wrong number with a command that silently printed
a different wrong one (it had no pattern to grep for):

```
git ls-files design | xargs grep -l 'chunk-set-id:' | wc -l
```

## 8. What is NOT verified, and must be before the plan closes

Two of the three open items an earlier draft carried are **closed by
measurement** and struck.

- **STRUCK — `mk`'s stdout shape.** Closed in §2. `mk encode` runs; it needs
  `--xpub` plus `--origin-path` plus one of `--policy-id-stub` / `--from-md1`.
  It emits **no header, ever**, and its default grouping is 5. Nothing about it
  is inferred.
- **STRUCK — whether `mk encode --from-md1` accepts a multi-chunk set (M-6).**
  It does. The flag is documented **Repeatable**, and repeating it across a real
  4-chunk `md1` set exits 0. The failure an earlier draft recorded was a
  **space-joined single value**, which is a usage error, not a capability gap.
  There is nothing here for this cycle's scope.
- **PARTLY DONE, and it must not be re-deferred — which existing invocations
  break.** An earlier draft deferred this wholesale to the plan. Doing it is
  what surfaced the P2/P4 ordering blocker above, so it belongs to the scope
  decision rather than after it. Enumerated so far: this repo's 18 argv call
  sites; `ms`'s own suite, where **31 of 76 test files** under
  `mnemonic-secret/crates/*/tests/` reference `--phrase` or `--hex`, out of 276
  test functions; `mt`'s refusal-text tests; `mnemonic-gui`'s four schema files.
  **Still to enumerate:** `md`'s, `mk`'s and `mnemonic`'s own suites, and any
  script outside these repos.
- **STILL OPEN — the in-memory shell-history question in §6h.** No command is
  specified for it because none is verified.
- **CLOSED — all four `mnemonic` exit-code cells are measured** (usage 64,
  invalid-artifact 1-or-2 by input shape, repair-applied 4,
  repair-uncorrectable 2). This bullet declared two of them open through three
  folds after they were filled; it was the **third** site of that correction,
  closed at two and missed here.
- **RECORD HYGIENE, so the plan does not re-open closed work (N-2).** This spec
  cites F-246, F-250, F-251, F-252 and F-253 as settled, and the behaviour is
  present in the binaries — verified during the fold: `mt encode -` works
  through a pipe, `mt`'s world-readable refusal carries the F-252 wording about
  only the file's own mode, and `me`'s terminal refusal fires at exit 2. **All five ARE
  closed, and an earlier revision of this bullet said the opposite (round-3
  M-1).** It grepped for the token `CLOSED`, found it on F-244 alone, and
  concluded the other five records were stale. The grep was true and the
  conclusion backwards: F-246, F-250, F-251, F-252 and F-253 each carry a dated
  `DONE` marker with commit SHAs.

  **The real finding is that this repo closes follow-ups in TWO vocabularies** —
  `CLOSED` and `DONE` — so a single-token sweep reports half the truth with
  total confidence. **P0 must not read an absent `CLOSED` as open work**: grep
  both, or the plan will schedule work that is already finished.

## 8a. What the structure gates say

**Both gates are now CLEAN on this file, and that is a change from the previous
revision** — which reported 7 structural defects and 2 malformed table rows, all
of them false positives, and documented them here rather than removing them.
Documenting a permanent FAIL teaches a reader to skim the gate's output, which
is how a real finding hides.

- **The five duplicate-section reports are gone.** They arose because
  `scripts/spec-structure-check.sh` keys a heading on its leading integer plus
  at most one letter, so five decimal-numbered subsections of section 6 all
  keyed to `6`. The subsections are now lettered, which the gate keys
  distinctly, and which its own comments show was the intended form. Real
  duplicates in section 6 are now visible again. `SPEC_engrave_transaction.md`
  still trips the same class 21 times and is a candidate for the same fix.
- **The two table-cell reports are gone.** They arose from escaped pipes inside
  phase-table cells, which neither gate honours — `plan-table-check.sh` says so
  in its own footer. The affected cells are rewritten to describe the pipeline
  in words instead of drawing it, so no cell contains a pipe and both gates
  count correctly without an exception.
- **The two cross-reference failures from the previous revision stay fixed.**
  They were sections of another document. **Naming the file is not enough**: the
  gate matches the section sigil wherever it appears, so an external reference
  that keeps the sigil after the filename still resolves against *this* file and
  still fails. External references here therefore drop the sigil entirely and
  read as *"section 3b"*. The bad form is described rather than reproduced,
  because writing it out re-creates it — and re-running the gate is what caught
  that.
- **THAT CLAIM WAS TOO CONFIDENT, and round 1 (B5) proved it.** It was stated
  document-wide while a third external reference still carried a sigil inside a
  code span — and because it named a section number this document also has, the
  gate resolved it against the wrong target and reported STRUCTURE OK. **A green
  gate is evidence about the references it could resolve, never about the ones
  it resolved to the wrong place.** That site is now de-sigilled, and the sweep
  that finds this class is to list EVERY sigil in the file and read each one,
  not to trust the exit code:

  ```
  grep -oE 'SECTION-SIGIL[0-9][0-9a-z.]*' design/SPEC_constellation_cli_uniformity.md \
    | sort | uniq -c | sort -rn
  ```

  (with the real sigil character in place of `SECTION-SIGIL`, which is written
  out that way here so this instruction does not itself become a hit.)
  **The command is given because a claim about this class is otherwise
  unverifiable** — a round-2 fold commit asserted a count of resolving
  references and reproduced nothing anybody could check (round-2 N-2). Today it
  reported **16 distinct sigils over 50 occurrences** when it was written.
  **No current count is quoted here, deliberately.** Every edit moves it, so a
  number written into this paragraph is false by the next fold — it has been
  wrong three times, including once in the same fold that added the sentence
  warning about it. The command is the claim; run it and read each hit. Note it
  does not normalise trailing dots, so `§6h.` and `§6h` count as two.

## 9. Out of scope, explicitly

### 9a. D7 — THIS CYCLE MOVES NOTHING BETWEEN TIERS

**RULED by the operator 2026-08-26, and it is the scope boundary the rest of
this section hangs off:** *"We can finish our plan keeping only features that
should remain where they are for our current plan."*

**The constellation has three tiers**, in the operator's own words: `md`/`mk`/
`ms`/`mt` do **m*1 string encoding**; `mnemonic-toolkit` does **fancy
processing** (BIP-85, SLIP-39, Electrum crypto, seed XOR, address derivation);
`mnemonic-engrave` does **payload prep and communication**. The goal is a
"clean, organized, and relatively symmetric" constellation.

**This cycle makes the encoding tier UNIFORM. It does not RELOCATE anything.**
Every rule in §6 applies to a feature already living where it belongs — **and
that stays true after §5c, because §5c decides moves without scheduling them.
Through P0–P4 all five relocating verbs remain in their current binaries and
receive §6's treatment there.** The tier cycle carries it with them:

| in scope, because it is already in the right tier | why |
| --- | --- |
| `--in` / `--out` / `-` on all four encoders | reading material and writing the artifact IS the encoding job; the operator ruled these "very good for all m\*-cli" |
| the argv refusal and its override | argv arrives at *that* process; `/proc/<pid>/cmdline` is the binary's own, and no other tool can refuse on its behalf |
| the world-readable and terminal gates | they guard the binary's **own** stdout, which is the artifact it just produced |
| grouping on request (stdout; the stderr card until D4's reversal, 2026-11-22), whitespace-only separators | presentation of the string that binary encodes |
| exit-code alignment | each tool's own vocabulary |
| `me sysw pack --expect` | payload prep, in the payload tier |

**The `repair` move (§5c, 2026-11-28) is executed by its own cycle**, specified
in mnemonic-toolkit `design/SPEC_repair_move.md`, not by this spec's phases. D7
still holds for P0–P4: nothing here moves a verb.

**DEFERRED to a tier-placement cycle, not resolved here:**

- **Where the `tx:` record is constructed.** `mt encode --qr` emits a `me sysw`
  record class — the encoding tier reaching into the payload tier. The operator
  has ruled that QR belongs out of `m*-cli` **and** that PSBT handling stays in
  `mt` (because a PSBT's end result is a string that gets engraved). Landing
  both is a separate design question with its own blast radius, and it is being
  ruled on separately.
- Anything that follows from that placement, including whether §10's acceptance
  pipeline keeps its current shape.

**WHY THE DEFERRAL IS THE RIGHT SHAPE, AND NOT A DODGE.** Uniformity and
relocation are independent: every §6 rule is true of `mt encode --qr` wherever
that flag ends up living, because the rules are about channels, permissions and
presentation rather than about which binary owns a record class. Bundling them
would make a cycle whose value is symmetry wait on a cycle whose value is
placement.

**AND WHY THE REVERSAL HAPPENED, recorded so nobody moves it a third time.**
The operator's own diagnosis: *"We had too narrow a view of the constellation
when we started."* This spec was written believing the constellation was four
CLIs plus `me`; it is six repos in three tiers, and `mnemonic-toolkit` — which
already ships a canonical display-grouping layer and an argv-secret taxonomy —
was not in view. The transaction verb has **already moved once this cycle**,
from `me` to `mt`, for reasons that were locally correct. A spec that records
only its current position invites the next move; this one records the reason.

### 9b. Also out of scope

- **QR-for-everything** (D2). `md`/`mk`/`ms` payloads engraved as plaintext QR
  needs new record classes, device rendering, plate layout and an S0 hardware
  gate. Its own spec.
- **A new umbrella binary** (D1).
- **`--json` schema uniformity** (§6b). Unbroken today, not uniform, and
  excluded on cost rather than on the false premise an earlier draft gave.
- **`decode`, `verify` and `inspect` stdout shapes** (§6a).
- **The clap-usage exit-code split, 2 versus 64** (§6f).
- **A declared-posture mechanism for argv** (D3). Declined by the operator; the
  override is the escape hatch.
- **F-247**, the NFC-fit line on `mt encode --qr` — deferred by the operator,
  unrelated to this cycle.

## 10. Acceptance

**The previous acceptance criterion could not be satisfied by any implementation
of §6, and this is C-2.** It named `md encode --in wallet.desc` and
`mk encode --in cosigner1.xpub`. Measured:

- **`md encode` does not consume a descriptor.** Handed a concrete output
  descriptor it exits 1 with *"template parse error: template contains no @i
  placeholders"*. It consumes a **BIP-388 template** plus `--key`/`--fingerprint`
  flags, and nothing in §6 gives it descriptor parsing.
- **`mk encode` does not consume a bare xpub, and needs a policy binding no
  `.xpub` file carries.** A bare xpub in a key file exits 64 — *"expected BIP-380
  origin notation `[fingerprint/path]xpub`"*. With a valid xpub and origin but no
  binding it exits 64 — *"at least one of --policy-id-stub or --from-md1 is
  required"*.
- **`md` and `mk` are therefore NOT independent producers.** A real cosigner card
  is bound to the descriptor's `md1` set through repeated `--from-md1`, so the
  two cannot sit side by side in one brace group. That is a sequencing fact, not
  a flaw, and the acceptance form now shows it.
- Only the `mt` line worked, and it is the one this spec did not need to change.

**The criterion below is written from what the tools consume.** Per the project
rule, *a gate that has never executed is a hypothesis, not a gate* — **P4 does
not close until this has been RUN**, with no `grep` and no `--group-size`.

Stage 1, because the cosigner card is derived from the descriptor:

```
md encode --in wallet.template --out wallet.md1
```

Stage 2, one group, one pack:

```
{
  cat wallet.md1
  mk encode --in cosigner1.keys --from-md1-set wallet.md1
  mt encode --qr --in tx.hex
} | me sysw pack --expect descriptor,cosigner,transaction --out payload.bin
```

- `wallet.template` holds a BIP-388 template — what `md encode` actually eats.
- `cosigner1.keys` holds BIP-380 origin notation, one record per line — the form
  `mk encode --keys` already requires today.
- **`--from-md1-set FILE` is the one piece of new surface this criterion
  introduces, and P3 owns it.** It is ergonomics, not capability: M-6 proved that
  repeating `--from-md1` across a 4-chunk set already works. Without it the
  binding needs a shell loop to expand the repeated flag — which would be the
  third workaround this spec exists to remove.
- `--expect` is what makes the group's exit status mean something (§6g).

**And the acceptance has a second half, which is the negative case.** The cycle
is not done until the same pipeline, with one producer made to refuse, **fails**
— exits non-zero and writes no payload. The C-1 reproduction is the test: today
those two runs are indistinguishable at exit 0.

Finally, the cycle is done when `ms encode --phrase "<a real seed>"` refuses,
names the exposure without echoing it, and prints the **exact** purge command
for the operator's shell (§6h).
