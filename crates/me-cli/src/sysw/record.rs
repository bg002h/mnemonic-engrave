//! Record classes for the systemwide container, and the two encoded ones.
//!
//! SPEC_systemwide_payloads §3.3.1 and §5.3.1. The normative rules live there;
//! this file implements them and restates none.
//!
//! WHY FREE TEXT AND PASSPHRASES ARE HEX-ENCODED, in one paragraph, because it
//! is the least obvious thing here: EPD §6.4 requires every record to be "the
//! canonical, unbroken string — no interior spaces, no hyphens, no grouping of
//! any kind", and uses LF as the record separator on the stated grounds that no
//! constellation string contains a newline. `Hello, World!` has a space,
//! `correct horse battery staple` has three, and Engrave Text's keyboard has a
//! newline key. Both new classes therefore break both clauses. Relaxing §6.4
//! for two classes would weaken it for all of them — records are engraved
//! VERBATIM, so a record carrying uncovered separator characters turns a scratch
//! on the operator's only copy into silently-absorbed damage. So the body is
//! encoded and the record stays canonical.
//!
//! Lowercase hex rather than base64 or base32: EPD §6.6 hashes the section in
//! its canonical LOWERCASE form, and hex is the only common encoding that
//! survives lowercasing unchanged.

use std::fmt::Write as _;
use zeroize::Zeroizing;

/// Prefixes are RESERVED. A record beginning with one whose body is not valid
/// lowercase hex is [`Class::Unknown`] and refused — never quietly treated as
/// free text, which would let a malformed record become an engraved plate.
/// Three more reserved prefixes — `key:`, `hash:`, `now:` — live in
/// `composer_records.rs` with their own body rules; `decode_body` below strips
/// only the three declared here, and every caller guards it with its own prefix
/// test.
pub const TEXT_PREFIX: &str = "text:";
pub const PASS_PREFIX: &str = "pass:";
/// A raw signed Bitcoin transaction, lowercase hex, for QR engraving. The body
/// must both decode as hex AND parse as a serialized transaction
/// ([`crate::sysw::tx`]) -- the prefix is reserved either way, so a body that
/// fails either check is [`Class::Unknown`], never demoted to free text.
///
/// **`me` READS this class and does not WRITE it.** `mt encode --qr`
/// produces it, which is where the transaction vocabulary lives: `mt` refuses
/// an input whose every satisfaction is empty (§8.3) before a record exists,
/// so the producer cannot emit what [`classify`](crate::sysw::classify) would
/// refuse. There is no `encode_tx` here for the same reason there is no
/// mnemonic generator -- every other constellation string comes from its own
/// tool too, and a second encoder is a second thing to drift.
pub const TX_PREFIX: &str = "tx:";
/// A transaction WITHOUT its witnesses that made a coin which another transaction in
/// this payload spends ([`crate::sysw::tx::Parents`]). It is evidence for the device and
/// is never cut. `me sysw pack --parent` writes it.
pub const PARENT_PREFIX: &str = "parent:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Mnemonic,
    Codex32Secret,
    Passphrase,
    FreeText,
    Descriptor,
    MdMk,
    /// One chunk of an `mt1` signed-transaction set (SPEC_mt_v0_1). Not
    /// secret: the record exists to be engraved in cleartext, so flash holds
    /// nothing the steel will not. An UNCONFIRMED one still reads as secret
    /// through `[mt-decode]` (`sysw::mt::mt_unconfirmed`), mirroring
    /// `[mdmk-decode]`.
    Mt,
    /// One `mr1` string: a single-string card or one chunk of a card, lowercase
    /// (S1 §14b). Not secret and not bearer; it has no confirmation walk.
    Mr,
    /// A `tx:`-prefixed raw signed transaction, for QR plates. Same secrecy
    /// reasoning as [`Class::Mt`]; classification already proved it parses,
    /// so no confirmation walk exists for it.
    Tx,
    /// `parent:` — see [`PARENT_PREFIX`]. Not secret. BEARER: of a parent with legacy
    /// inputs the signatures are in it.
    Parent,
    Address,
    /// `key:` — a cosigner `[fingerprint/path]xpub` for the composer's seating
    /// (SPEC_wallet_policy_composer.md §6a). Not secret, not bearer.
    Key,
    /// `hash:` — a 32-byte sha256 digest for a hashlock. Not secret.
    Hash,
    /// `now:` — the pack time (and optional height), a lower bound the device
    /// echoes. Not secret.
    Now,
    /// A hashlock PREIMAGE plate: the `ms1` kind-`0x03` string under the id
    /// `hash` (SPEC_ms_hashlock §1 rule 2). SECRET and BEARER.
    Preimage,
    /// `phrase:` — a hashlock phrase and its method selector (H6 §3.1).
    /// SECRET and BEARER.
    Phrase,
    Unknown,
}

impl Class {
    /// The record class named for an operator. Names the class, never the
    /// record. `me`'s `class_name` is this.
    pub fn name(self) -> &'static str {
        match self {
            Class::Mnemonic => "BIP-39 mnemonic",
            Class::Codex32Secret => "codex32 secret",
            Class::Passphrase => "passphrase",
            Class::FreeText => "free text",
            Class::Descriptor => "descriptor",
            Class::MdMk => "md1/mk1 card",
            Class::Mt => "mt1 chunk",
            Class::Mr => "mr1 string",
            Class::Tx => "raw transaction",
            Class::Parent => "parent transaction (parent:)",
            Class::Address => "address",
            Class::Key => "cosigner key (key:)",
            Class::Hash => "sha256 hashlock (hash:)",
            Class::Now => "pack time (now:)",
            Class::Preimage => "hashlock preimage plate",
            Class::Phrase => "hashlock phrase (phrase:)",
            Class::Unknown => "unrecognised record",
        }
    }

    /// §3.3.1. Extends the shipped predicate (`seal/session.go:17`, which is
    /// `ClassCodex32Secret || ClassMnemonic`) with [`Class::Passphrase`].
    ///
    /// [`Class::FreeText`] is deliberately NOT secret even though an operator
    /// may put anything in it: a class states what the format guarantees, not
    /// what a human might do, and a class claiming secrecy it cannot enforce is
    /// the over-claim F-123 was filed against.
    pub fn is_secret(self) -> bool {
        matches!(
            self,
            Class::Mnemonic
                | Class::Codex32Secret
                | Class::Passphrase
                | Class::Preimage
                | Class::Phrase
        )
    }

    /// BEARER: whoever reads it can spend with it, without needing anything
    /// else. Distinct from [`Class::is_secret`] — a secret is key material, a
    /// bearer record is an already-signed instrument — but the two share the
    /// property that matters at a public channel: **neither may appear on argv**
    /// (P5 I-1).
    ///
    /// `MdMk`, `Descriptor` and `Address` are deliberately NOT bearer: they are
    /// watch-only, a leak costs privacy rather than funds, and the sibling CLIs
    /// take them positionally by design (`md verify <STRINGS>…`).
    /// H6: a hashlock preimage and a hashlock phrase are BOTH — key material
    /// AND, for a key-less hashlock path, everything spending needs. They are
    /// secret and bearer, and the argv gate follows from either.
    pub fn is_bearer(self) -> bool {
        matches!(
            self,
            Class::Mt | Class::Tx | Class::Parent | Class::Preimage | Class::Phrase
        )
    }

    /// What must never cross a public channel — `/proc/<pid>/cmdline`, `ps`, or
    /// a shell history file that outlives the machine.
    ///
    /// **RULED 2026-08-26:** *"we want uniform behavior with secret bearing
    /// between ms1 and passwords and mt1 to the extent we can."* Before that,
    /// the argv gate refused a `tx:` record and an `mt1` string while accepting
    /// a BIP-39 mnemonic, an `ms1` string and a `pass:` record at exit 0 in
    /// silence — it refused a TRANSACTION and accepted a SEED PHRASE.
    ///
    /// Secret and bearer differ in kind — one is key material, the other an
    /// already-signed instrument — but at a public channel they are the same
    /// problem, so they get the same answer.
    pub fn is_argv_forbidden(self) -> bool {
        self.is_secret() || self.is_bearer()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecordError {
    /// A reserved prefix with a body that is not valid lowercase hex.
    BadHex,
    /// Hex decoded, but the bytes are not UTF-8.
    NotUtf8,
    /// Not one of the encoded classes.
    NotEncoded,
}

/// Whether the SeedHammer II can put `c` on a free-text plate (F-706): the
/// device panics at the engrave step on any other rune of a `text:` record.
///
/// The operator picks the face on the device, so a rune must be in BOTH of the
/// fork's plate fonts, `font/sh` and `font/constant`; a line feed breaks the
/// line and needs no glyph. `tests/plate_font.rs` compares this with the two
/// font files of the `third_party/seedhammer` submodule.
pub fn plate_has_glyph(c: char) -> bool {
    matches!(c, '\n' | ' '..='~')
}

/// Encode free text as a canonical record.
pub fn encode_text(s: &str) -> String {
    format!("{TEXT_PREFIX}{}", hex_lower(s.as_bytes()))
}

/// Encode a passphrase as a canonical record.
///
/// `Zeroizing` because the intermediate hex is as sensitive as the passphrase:
/// it is a reversible encoding, not a hash.
pub fn encode_pass(s: &str) -> Zeroizing<String> {
    Zeroizing::new(format!("{PASS_PREFIX}{}", hex_lower(s.as_bytes())))
}

/// Decode a `text:` or `pass:` record's body back to its bytes.
pub fn decode_body(record: &str) -> Result<Zeroizing<Vec<u8>>, RecordError> {
    let body = record
        .strip_prefix(TEXT_PREFIX)
        .or_else(|| record.strip_prefix(PASS_PREFIX))
        .or_else(|| record.strip_prefix(TX_PREFIX))
        .or_else(|| record.strip_prefix(PARENT_PREFIX))
        .ok_or(RecordError::NotEncoded)?;
    unhex_lower(body).ok_or(RecordError::BadHex)
}

/// Decode to a `String`, for the consumers that need text rather than bytes.
pub fn decode_text(record: &str) -> Result<Zeroizing<String>, RecordError> {
    let b = decode_body(record)?;
    let s = std::str::from_utf8(&b).map_err(|_| RecordError::NotUtf8)?;
    Ok(Zeroizing::new(s.to_owned()))
}

/// The most characters a `pass:` record holds: the SeedHammer's passphrase
/// screen (`passphrase.MaxLen` in the fork) and the toolkit take no more.
pub const PASS_MOST: usize = 100;

/// What takes `pass` out of the 1 to [`PASS_MOST`] printable ASCII characters
/// (U+0020 to U+007E) that the device and the toolkit both take; `None` for a
/// passphrase inside the limit. The words follow "the passphrase ...". They name
/// an unseen character and its place, never one that a reader can see.
pub fn pass_over_limit(pass: &str) -> Option<String> {
    let bad = (1..)
        .zip(pass.chars())
        .find(|(_, c)| !matches!(c, ' '..='~'));
    let Some((n, c)) = bad else {
        return if pass.is_empty() {
            Some("is empty".into())
        } else {
            (pass.len() > PASS_MOST).then(|| format!("is longer than {PASS_MOST} characters"))
        };
    };
    let name = match c {
        '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}' => "a line break",
        '\t' => "a tab",
        c if c.is_control() => "a control character",
        '\u{a0}' => "a no-break space",
        '\u{200b}' => "a zero-width space",
        '\u{feff}' => "a byte-order mark",
        _ => {
            return Some(format!(
                "holds a character that is not printable ASCII at character {n}"
            ))
        }
    };
    Some(format!(
        "holds {name} (U+{:04X}) at character {n}",
        u32::from(c)
    ))
}

/// What a passphrase has at its ends that a reader cannot see (constellation
/// uniformity spec §6j J4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassEdge {
    /// It begins or ends with a space, a tab or a byte-order mark.
    Spaces,
    /// It holds nothing else.
    OnlySpaces,
}

/// Judge a passphrase's ends by §6j J4: past every trailing LF or CRLF (a
/// second one must not hide the space before it), at each end U+FEFF, U+0009
/// and every character whose NFKD form is exactly U+0020. Judged before NFKD,
/// so a leading U+00B4 is not a space.
pub fn pass_edge(pass: &str) -> Option<PassEdge> {
    let mut line = pass;
    while let Some(s) = line.strip_suffix('\n') {
        line = s.strip_suffix('\r').unwrap_or(s);
    }
    let kept = line.trim_matches(|c| {
        matches!(
            c,
            '\t' | ' ' | '\u{a0}' | '\u{2000}'
                ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    });
    if kept.len() == line.len() {
        None
    } else if kept.is_empty() {
        Some(PassEdge::OnlySpaces)
    } else {
        Some(PassEdge::Spaces)
    }
}

/// Indices of [`Class::MdMk`] records that are NOT decode-confirmed (spec §12.6).
///
/// Projection of [`mdmk_unconfirmed_why`]; kept for the frozen vectors.
pub fn mdmk_unconfirmed(records: &[String]) -> Vec<usize> {
    mdmk_unconfirmed_why(records)
        .into_iter()
        .map(|(i, _)| i)
        .collect()
}

/// Why an md1/mk1 record is unconfirmed.
///
/// F-449 stage 4a (SPEC_liana_unspendable_internal_key §6a, §8.9): the walk
/// below reduced every decoder answer to `.is_ok()`, so a well-formed md1 at a
/// wire version this build does not read was reported exactly like a broken
/// one -- "could not decode", with nothing naming the version. The version is
/// the one fact the operator needs (a newer `me`, or newer firmware, reads it),
/// so it is carried out rather than discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unconfirmed {
    /// The real decoder refused it: an incomplete set, a foreign chunk, or a
    /// string that passes its checksum and does not decode.
    Undecodable,
    /// An md1 whose header carries a wire version this build does not read.
    /// The `u8` is that version.
    UnsupportedWireVersion(u8),
}

impl Unconfirmed {
    /// The operator-facing reason, for the `UnsupportedWireVersion` case; the
    /// accepted set comes from md-codec's own `Display`, never a second copy.
    pub fn version_note(&self) -> Option<String> {
        match self {
            Unconfirmed::Undecodable => None,
            Unconfirmed::UnsupportedWireVersion(got) => Some(format!(
                "an md1 this build of me does not read -- {}",
                md_codec::Error::WireVersionMismatch { got: *got }
            )),
        }
    }
}

/// Map an md-codec decode result to a verdict: `None` is confirmed.
fn md_verdict<T>(r: Result<T, md_codec::Error>) -> Option<Unconfirmed> {
    match r {
        Ok(_) => None,
        Err(md_codec::Error::WireVersionMismatch { got }) => {
            Some(Unconfirmed::UnsupportedWireVersion(got))
        }
        Err(_) => Some(Unconfirmed::Undecodable),
    }
}

/// [`Class::MdMk`] records that are NOT decode-confirmed (spec §12.6), each
/// with the reason: `(index, why)` for every unconfirmed record, sorted by
/// index. [`mdmk_unconfirmed`] is this with the reasons dropped, so the two can
/// never disagree about WHICH records.
///
/// Groups by `(hrp, chunk_set_id)` exactly as `seal::record::decode_public_set`
/// does (`crates/me-cli/src/seal/record.rs:192`) — R1-I2: filter the iteration,
/// never the indices — but REPORTS instead of refusing: an incomplete or
/// non-decoding group marks its members unconfirmed and returns.
///
/// The returned indices are into the CALLER'S slice, whatever else it holds. A
/// caller that pre-filtered to the `MdMk` records and then reported those
/// positions would name the wrong record to the operator, which is R1-I2 said
/// the other way round.
///
/// **Why the grouping is duplicated rather than delegated.** `decode_public_set`
/// answers a different question — "may this whole public section be sealed" — and
/// its `chunk_key` is private to a FROZEN module (spec decision 1). The rule the
/// two share is §12.6's grouping, so
/// [`tests::the_two_walks_agree_wherever_both_have_an_answer`] pins them against
/// each other instead of leaving the copy unwatched.
///
/// **Also emits the R2/R6 chunk_set_id mismatch warning** (stderr) for a
/// CONFIRMED `mk1` group whose stamped id was not derived from its content
/// — the third of me-cli's three reassembly surfaces
/// (`design/agent-reports/impl-me-cli-csid-warning.md`). The return value says
/// nothing about it; the side effect is on every call.
///
/// **Callers, and the one-walk-call rule.** Because of that side effect, each
/// surface must call the walk ONCE per invocation — replace a call, never add
/// one beside it (`tests/sysw_cli.rs` pins that `pack` and `show` do not
/// double-warn). The callers are `report_unconfirmed` (`me sysw pack`) and
/// `print_records` (`me sysw show`), plus the projection [`mdmk_unconfirmed`]
/// (the frozen vectors in `sysw/vectors.rs`). `sysw::expect::check`
/// (`--expect`) comes before `report_unconfirmed` in one run, so it takes
/// [`mdmk_unconfirmed_why_quiet`].
/// The sealing explanation uses [`mdmk_unconfirmed_quiet`] for the same reason.
pub fn mdmk_unconfirmed_why(records: &[String]) -> Vec<(usize, Unconfirmed)> {
    mdmk_walk(records, true)
}

/// [`mdmk_unconfirmed`] without the stamped chunk-set-id warning: the same
/// verdicts, and nothing printed. For a caller that walks before the walk
/// whose warning the operator should see once (bug hunt E4: the `pack`
/// sealing line).
pub fn mdmk_unconfirmed_quiet(records: &[String]) -> Vec<usize> {
    mdmk_unconfirmed_why_quiet(records)
        .into_iter()
        .map(|(i, _)| i)
        .collect()
}

/// [`mdmk_unconfirmed_why`] without the warning, as [`mdmk_unconfirmed_quiet`].
pub fn mdmk_unconfirmed_why_quiet(records: &[String]) -> Vec<(usize, Unconfirmed)> {
    mdmk_walk(records, false)
}

fn mdmk_walk(records: &[String], warn: bool) -> Vec<(usize, Unconfirmed)> {
    let mut out: Vec<(usize, Unconfirmed)> = Vec::new();
    let mut groups: Vec<(char, Option<u32>, Vec<usize>)> = Vec::new();
    for card in mdmk_cards(records) {
        match card.readable {
            true => groups.push((
                card.hrp,
                card.csid,
                card.members.iter().map(|&(i, _)| i).collect(),
            )),
            // Fail CLOSED. A record whose card identity cannot be read cannot be
            // grouped, so nothing could ever confirm it.
            //
            // REACHABLE, and I first wrote that it was not. `validate_record`
            // TRIMS before it validates (`seal/record.rs:118`) while the decoders
            // below are handed the record as given — so ` md1…` classifies
            // `MdMk` and then fails `unwrap_string` with "does not start with HRP
            // md1". `decode_public_set` has the same asymmetry and the same
            // answer, which is why the two walks still agree.
            // See `a_record_whose_card_identity_cannot_be_read_is_unconfirmed`.
            false => out.push((card.members[0].0, Unconfirmed::Undecodable)),
        }
    }

    let mut compared = Vec::new();
    for (hrp, csid, idxs) in groups {
        let set: Vec<&str> = idxs.iter().map(|&i| records[i].as_str()).collect();
        // The real decoders are the arbiter — semantics-bound, per §12.6. A
        // BCH verifier is not one: that is the whole point of the rule.
        let verdict = match (hrp, csid) {
            ('d', Some(_)) => md_verdict(md_codec::reassemble(&set)),
            ('d', None) => md_verdict(md_codec::decode_md1_string(set[0])),
            // R2/R6 (`design/agent-reports/impl-me-cli-csid-warning.md`):
            // bind the card on success (the verdict is still `None` --
            // confirmed -- iff decode succeeded) to
            // recompute-and-warn on a stamped/derived chunk_set_id
            // mismatch. The mutation gate for THIS surface is deleting the
            // `warn_chunk_set_id_mismatch` line in the `Ok` arm.
            ('k', _) => match mk_codec::decode(&set) {
                Ok(card) => {
                    let ids = crate::csid_warn::chunk_set_id_comparison(&set, &card);
                    // A card given twice is one card.
                    if warn && !compared.contains(&ids) {
                        crate::csid_warn::warn_chunk_set_id_mismatch(ids);
                        compared.push(ids);
                    }
                    None
                }
                Err(_) => Some(Unconfirmed::Undecodable),
            },
            _ => Some(Unconfirmed::Undecodable),
        };
        if let Some(why) = verdict {
            out.extend(idxs.into_iter().map(|i| (i, why)));
        }
    }

    out.sort_unstable_by_key(|&(i, _)| i);
    out
}

/// The codec's sentence when the card holding record `i` has a version, a
/// field, a type or reserved bits this release does not read (T1 to T5), else
/// `None` (R49).
pub fn unread_sentence(records: &[String], i: usize) -> Option<String> {
    let card = mdmk_cards(records)
        .into_iter()
        .find(|c| c.members.iter().any(|&(m, _)| m == i))?;
    // A record whose header cannot be read is asked on its own.
    let set: Vec<&str> = card
        .members
        .iter()
        .map(|&(m, _)| records[m].trim())
        .collect();
    unread_in(card.hrp, card.csid.is_some(), &set)
}

/// [`unread_sentence`] for the strings of one card. `chunked` is false for a
/// card with no chunk-set id.
pub(crate) fn unread_in(hrp: char, chunked: bool, set: &[&str]) -> Option<String> {
    if hrp == 'k' {
        match mk_codec::decode(set) {
            Err(
                e @ (mk_codec::Error::UnsupportedVersion(_)
                | mk_codec::Error::VersionDisagrees { .. }
                | mk_codec::Error::UnsupportedCardType(_)
                | mk_codec::Error::ReservedBitsSet
                | mk_codec::Error::WalletTieCountZero
                | mk_codec::Error::WalletTiesNotAscending),
            ) => Some(e.to_string()),
            _ => None,
        }
    } else {
        let r = if set.len() == 1 && !chunked {
            md_codec::decode_md1_string(set[0]).map(drop)
        } else {
            md_codec::reassemble(set).map(drop)
        };
        match r {
            Err(
                e @ (md_codec::Error::WireVersionMismatch { .. }
                | md_codec::Error::VersionDisagrees { .. }
                | md_codec::Error::UnknownTlv { .. }),
            ) => Some(e.to_string()),
            _ => None,
        }
    }
}

/// One md1 or mk1 card as `[mdmk-decode]` groups it (S1 §14d).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MdMkCard {
    /// `'d'` for md1, `'k'` for mk1.
    pub hrp: char,
    pub csid: Option<u32>,
    /// The count of the group's FIRST string; the group is full at that many.
    pub count: u8,
    /// `(index into the caller's slice, chunk index)` in the order the strings
    /// were given; a single string has chunk index 0.
    pub members: Vec<(usize, u8)>,
    /// False for a record whose card identity cannot be read: it is its own
    /// card and nothing confirms it.
    pub readable: bool,
}

/// `[mdmk-decode]`'s grouping, by RUNS (S1 §14d): a record joins the latest
/// group of its (hrp, chunk-set id) while that group holds fewer strings than
/// the count of the group's FIRST string (matching the fork's port; §14d is silent), and otherwise opens a new group. So two complete copies
/// of one card are two groups, each of which confirms on its own, where the
/// previous grouping by (hrp, chunk-set id) alone read them as one over-full
/// group. A non-chunked string, and a string whose identity cannot be read, is
/// a card alone. The cards are returned in the order of their first record.
///
/// This is the one grouping: `mdmk_unconfirmed_why`, the kit rule and F1, F2
/// and F4 all read it.
pub(crate) fn mdmk_cards(records: &[String]) -> Vec<MdMkCard> {
    use std::collections::HashMap;
    let mut cards: Vec<MdMkCard> = Vec::new();
    // (hrp, csid) -> the latest group, as an index into `cards`.
    let mut latest: HashMap<(char, u32), usize> = HashMap::new();
    for (i, r) in records.iter().enumerate() {
        if super::classify(r) != Class::MdMk {
            continue;
        }
        let kind = crate::seal::record::validate_record(r).ok();
        let header = kind.and_then(|k| match k {
            crate::seal::record::RecordKind::Ms => None,
            _ => crate::seal::record::chunk_header(r, k).ok(),
        });
        match header {
            Some((hrp, Some((csid, count, index)))) => {
                let joins = latest
                    .get(&(hrp, csid))
                    .copied()
                    .filter(|&g| cards[g].members.len() < usize::from(cards[g].count));
                match joins {
                    Some(g) => cards[g].members.push((i, index)),
                    None => {
                        latest.insert((hrp, csid), cards.len());
                        cards.push(MdMkCard {
                            hrp,
                            csid: Some(csid),
                            count,
                            members: vec![(i, index)],
                            readable: true,
                        });
                    }
                }
            }
            Some((hrp, None)) => cards.push(MdMkCard {
                hrp,
                csid: None,
                count: 1,
                members: vec![(i, 0)],
                readable: true,
            }),
            None => cards.push(MdMkCard {
                hrp: if r
                    .trim()
                    .as_bytes()
                    .get(1)
                    .is_some_and(|b| b.eq_ignore_ascii_case(&b'k'))
                {
                    'k'
                } else {
                    'd'
                },
                csid: None,
                count: 1,
                members: vec![(i, 0)],
                readable: false,
            }),
        }
    }
    cards
}

/// Card identity: the HRP discriminant plus the 20-bit chunk-set id, or `None`
/// when the record is not chunked (and is therefore its own card).
///
/// DELEGATES to `seal::record::chunk_key`, which the operator made `pub(crate)`
/// on 2026-08-12 for exactly this. It used to be a hand-copy, and a hand-copy of
/// a grouping rule is how the two drift.
///
/// **The `Ms` arm is NOT delegated, and that is the whole reason this wrapper
/// exists.** `seal`'s version is `unreachable!()` there — correct for its
/// caller, which refuses secret records first — but this rule runs over a
/// payload the DEVICE was handed, so an `ms1` reaching it is a disagreement
/// between `classify` and `validate_record`, not an impossibility. Delegating
/// that arm would turn a defensive `None` into a panic on the device.
/// The HRP discriminant of a card record — `'d'` for `md1`, `'k'` for `mk1` —
/// or `None` for anything that is not a readable card.
///
/// **`--expect descriptor` and `--expect cosigner` resolve through this, and
/// neither may resolve through [`Class::MdMk`].** That variant covers both
/// card kinds, so an `MdMk`-keyed test cannot tell a descriptor card from a
/// cosigner card — and that is the funds case: `--expect descriptor,cosigner`
/// would be satisfied by the `md1` records alone, so a refusing `mk encode`
/// still yields exit 0 with the cosigner card missing, and the operator
/// believes a backup is complete when it is not.
///
/// Since S2 `--expect descriptor` carries a SECOND disjunct,
/// [`Class::Descriptor`] — §5.2's single re-encoded record, the other route a
/// descriptor takes to the device. It is exact where `MdMk` is ambiguous: no
/// cosigner card can reach it.
///
/// **This is the deliberate widening of a narrow access path.** The HRP is
/// reachable only through `seal::record::chunk_key`, whose `Ms` arm is
/// `unreachable!()`. Exposing THAT to a new call site is how a panic ships. So
/// the wrapper below — which maps `Ms` to a defensive `None` — is what gets
/// widened, and callers get the HRP alone rather than the whole `chunk_key`
/// pair, because the chunk-set id has no reader outside this module.
pub fn card_hrp(record: &str) -> Option<char> {
    let kind = crate::seal::record::validate_record(record).ok()?;
    chunk_key(record, kind).map(|(hrp, _)| hrp)
}

fn chunk_key(s: &str, kind: crate::seal::record::RecordKind) -> Option<(char, Option<u32>)> {
    use crate::seal::record::RecordKind;
    match kind {
        RecordKind::Ms => None,
        // Every error from `seal`'s version — undecodable string, unrecognised
        // header variant — means "not groupable", which is this rule's
        // fail-closed answer. The mapping is total, so no case is lost.
        _ => crate::seal::record::chunk_key(s, kind).ok(),
    }
}

fn hex_lower(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut acc, x| {
        let _ = write!(acc, "{x:02x}");
        acc
    })
}

/// Strictly lowercase, strictly even-length. Uppercase is rejected rather than
/// accepted-and-lowercased: EPD §6.6 hashes the record as it appears on the
/// wire, so two spellings of one body would be two different digests.
///
/// Shared with `composer_records` (whose `phrase:` body is secret), which pins
/// this exact grammar in a unit test: change what it accepts and that reds.
pub(crate) fn unhex_lower(s: &str) -> Option<Zeroizing<Vec<u8>>> {
    // `% 2 != 0` rather than `is_multiple_of` — unstable on CI's Rust.
    // `manual_is_multiple_of` does not exist on CI's PINNED clippy (0.1.85)
    // either, so naming it below is itself an unknown lint there under
    // `-D warnings` (F-361) — `unknown_lints` must be allowed too, for the
    // toolchain where the lint being allowed does not exist yet.
    #[allow(unknown_lints)]
    #[allow(clippy::manual_is_multiple_of)]
    let odd = s.len() % 2 != 0;
    if odd {
        return None;
    }
    let mut out = Zeroizing::new(Vec::with_capacity(s.len() / 2));
    let b = s.as_bytes();
    for pair in b.chunks(2) {
        let hi = nibble(pair[0])?;
        let lo = nibble(pair[1])?;
        // `|` and `^` are EQUIVALENT here and cargo-mutants reports the swap as
        // missed. It is a true equivalent mutant, not a coverage gap: `hi << 4`
        // occupies bits 4..7 and `lo` bits 0..3, so the operands never share a
        // set bit and both operators yield the same byte for every input. Left
        // as `|` because it states the intent; recorded so the next run does not
        // spend a round rediscovering it.
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_the_characters_epd_6_4_forbids_raw() {
        // Vector S-G. This is the case the whole encoding exists for: a space,
        // a newline (the record SEPARATOR itself) and a non-ASCII byte.
        let s = "Hello, World!\nsecond line — é";
        let rec = encode_text(s);
        assert!(
            !rec.contains(' '),
            "an encoded record may not contain a space"
        );
        assert!(
            !rec.contains('\n'),
            "an encoded record may not contain the separator"
        );
        assert!(rec.is_ascii(), "an encoded record must be ASCII");
        assert_eq!(&*decode_text(&rec).unwrap(), s);
    }

    #[test]
    fn encoding_is_lowercase_so_it_survives_canonicalisation() {
        // EPD §6.6 hashes the LOWERCASE form. An encoding with uppercase would
        // hash differently before and after canonicalisation.
        let rec = encode_text("\u{00FF}\u{00AB}");
        assert_eq!(rec, "text:c3bfc2ab");
        assert_eq!(rec, rec.to_lowercase());
    }

    #[test]
    fn uppercase_hex_is_refused_not_accepted() {
        assert_eq!(decode_body("text:C3BF"), Err(RecordError::BadHex));
    }

    #[test]
    fn a_reserved_prefix_with_a_bad_body_is_an_error_not_free_text() {
        // The reservation: never quietly treat a malformed record as text.
        for bad in ["text:zz", "text:abc", "pass:!!", "text:"] {
            if bad == "text:" {
                assert_eq!(&**decode_body(bad).unwrap(), b"", "empty body is valid hex");
                continue;
            }
            assert_eq!(decode_body(bad), Err(RecordError::BadHex), "{bad}");
        }
    }

    #[test]
    fn an_unprefixed_record_is_not_encoded() {
        assert_eq!(decode_body("md1qqq"), Err(RecordError::NotEncoded));
    }

    #[test]
    fn passphrase_is_secret_and_free_text_is_not() {
        assert!(Class::Passphrase.is_secret());
        assert!(Class::Mnemonic.is_secret());
        assert!(Class::Codex32Secret.is_secret());
        assert!(
            !Class::FreeText.is_secret(),
            "a class may not claim secrecy it cannot enforce"
        );
        assert!(!Class::MdMk.is_secret());
        assert!(!Class::Descriptor.is_secret());
        assert!(!Class::Address.is_secret());
        assert!(!Class::Unknown.is_secret());
    }

    /// `encode_pass` had NO test until cargo-mutants pointed it out: three of its
    /// mutants — returning an empty string, and returning `"xyzzy"` — all
    /// survived. My own nine hand-written mutants missed it entirely, because I
    /// mutated the code I was thinking about and not the function I had written
    /// and forgotten to exercise. That is the argument for generating mutants
    /// from the AST rather than from the author's memory.
    #[test]
    fn pass_round_trips_and_is_prefixed() {
        let secret = "abandon abandon abandon abandon abandon";
        let rec = encode_pass(secret);
        assert!(
            rec.starts_with(PASS_PREFIX),
            "must carry the reserved prefix"
        );
        assert_ne!(
            &*rec, PASS_PREFIX,
            "an empty body is not an encoding of this"
        );
        assert!(
            !rec.contains(' '),
            "the encoded record may not contain a space"
        );
        assert_eq!(&*decode_text(&rec).unwrap(), secret);
    }

    /// The two encoders must not be interchangeable: a `pass:` record consumed
    /// as free text would engrave a passphrase onto a plate.
    #[test]
    fn text_and_pass_have_different_prefixes_for_the_same_body() {
        let body = "hello";
        assert_ne!(encode_text(body), *encode_pass(body));
        assert_eq!(
            decode_body(&encode_text(body)).unwrap().to_vec(),
            decode_body(&encode_pass(body)).unwrap().to_vec(),
            "same bytes, different prefix"
        );
    }

    #[test]
    fn empty_text_round_trips() {
        assert_eq!(&*decode_text(&encode_text("")).unwrap(), "");
    }

    // ---------------------------------------------------------------------
    // `[mdmk-decode]` — spec §12.6, ruled in as §13 D6.
    //
    // REAL CARDS, not hand-built fixtures: the reassembler is the arbiter of
    // what a card set is, so a fixture invented to make a test pass would only
    // pin my idea of the format. Every string below is lifted verbatim from a
    // shipped vector, and its chunk header was MEASURED, not assumed:
    //
    //   md1fv9wjpq…  chunk_set_id 101938, chunks 0,1,2 of 3   (seal vector D/E)
    //   md1fe4dazs…  chunk_set_id 831896, chunk  0    of 6    (seal vector G)
    //   md1yqpqq…    NOT chunked, decodes on its own          (tests/cli.rs)
    //   mk1ppzg69p…  a complete 2-chunk mk1 set               (tests/prop.rs)
    //   mk1ppykrep…  chunk 0 of a 2-chunk mk1 set             (seal vector G)
    // ---------------------------------------------------------------------

    /// Chunk 0 of 3, chunk_set_id 101938. Also the `MD1` every other sysw
    /// fixture uses — so the whole existing vector set carries an UNCONFIRMED
    /// record, which is worth knowing.
    const MD1_A: &str = "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk";
    const MD1_B: &str = "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax";
    const MD1_C: &str = "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd";
    /// Chunk 0 of 6 of a DIFFERENT set — 831896, not 101938.
    const MD1_OTHER: &str =
        "md1pukxvpgqyz80tcggqpsgwzyxp0nzdx5fvq25xmtjfzgnpx0g670cqqqqqq9nmzdp9frd6dzgrc4d9ljkmuaul";
    /// Not chunked at all: its own card, and it decodes.
    const MD1_SINGLE: &str = "md1pqqgqpsqw3qj3kpgceney";
    const MK1_A: &str = "mk1ppzg69pqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3kpcs7kp2sgck9u5j";
    const MK1_B: &str =
        "mk1ppzg69ppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07txc3pmnyyd52jd";
    /// Chunk 0 of a 2-chunk mk1 set whose second chunk is absent here.
    const MK1_LONE: &str = "mk1ppykrepqpcqjtpuhfzdx5fvqquzg3vs75yqgvu4nmzdp9frd6dzth6a6dsg03a7vumxauudheg9tjlrm6mxahd48msp02htmy0zzluem0fj0";
    const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon about";

    fn recs(ss: &[&str]) -> Vec<String> {
        ss.iter().map(|s| (*s).to_string()).collect()
    }

    /// 32 bytes of seed entropy wrapped into a BCH-valid `md1` — the smuggling
    /// case spec §5.3.2 names, built the way a defective sealer would build it.
    ///
    /// This is `[mdmk-decode]`'s DECODE-FAILURE arm, and it is a unit test rather
    /// than a vector because making one needs the encoder: the vectors file
    /// carries only records, and this record has to be constructed.
    ///
    /// `fill` selects WHICH failure. `0xAB` sets the chunked-flag bit with a
    /// wrong wire version, which the two implementations reach by different
    /// routes (both ending at unconfirmed — see `sysw/confirm.go`). `0x01`
    /// leaves the flag clear, so both take the NON-CHUNKED path and the port
    /// tests the same grouping arm this one does.
    fn entropy_smuggled_as_md1(fill: u8) -> String {
        md_codec::codex32::wrap_payload(&[fill; 32], 32 * 8)
            .expect("32 bytes must wrap into a codex32 md1 string")
    }

    #[test]
    fn a_lone_chunk_of_a_declared_set_is_unconfirmed() {
        // The set declares 3 chunks and one is present, so nothing reassembles
        // and §12.6 leaves it unconfirmed. Nothing is REFUSED — that is D6.
        assert_eq!(mdmk_unconfirmed(&recs(&[MD1_A])), vec![0]);
    }

    #[test]
    fn the_complete_set_is_confirmed() {
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MD1_A, MD1_B, MD1_C])),
            Vec::<usize>::new()
        );
    }

    /// **Group by `(hrp, chunk_set_id)`, never by HRP alone.** Grouping by HRP
    /// puts four `md1` records in one group, the header declares 3, and a
    /// COMPLETE set is reported unconfirmed — the R1-I2 shape, and the reason
    /// §12.6 states the key rather than saying "by card".
    #[test]
    fn grouping_is_by_chunk_set_id_not_by_hrp_alone() {
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MD1_A, MD1_B, MD1_C, MD1_OTHER])),
            vec![3],
            "the complete 101938 set must confirm even beside a stray chunk of 831896"
        );
    }

    /// R1-I2 said the other way round: filter the ITERATION, never the indices.
    /// A walk that collected the `MdMk` records first and reported positions in
    /// THAT list would name record 0 here, which is the seed.
    #[test]
    fn the_indices_are_into_the_callers_list_not_a_filtered_one() {
        assert_eq!(
            mdmk_unconfirmed(&recs(&[SEED, encode_text("hi").as_str(), MD1_A])),
            vec![2]
        );
    }

    /// The arm the R0-I1 review named: `ValidMD` is a pure BCH verifier, so seed
    /// entropy wraps into a record that classifies `MdMk` — not secret, no flag.
    /// §12.6 is what closes it: the record does not decode, so it is unconfirmed,
    /// and an unconfirmed record counts as SECRET for flag evaluation.
    #[test]
    fn a_bch_valid_md1_carrying_entropy_does_not_decode_and_is_unconfirmed() {
        let smuggled = entropy_smuggled_as_md1(0xAB);
        assert_eq!(
            super::super::classify(&smuggled),
            Class::MdMk,
            "the premise: BCH validity alone makes this a non-secret class"
        );
        assert!(
            !Class::MdMk.is_secret(),
            "…and the class itself claims nothing"
        );
        assert_eq!(mdmk_unconfirmed(&recs(&[&smuggled])), vec![0]);
    }

    /// The non-chunked arm, and the mutant it kills: a walk that gave every
    /// non-chunked record the SAME group key would decode only the first of them
    /// and call the rest confirmed. Here the first decodes and the second does
    /// not, so collapsing the key silently confirms the smuggled entropy.
    #[test]
    fn two_non_chunked_md1_records_are_two_cards_not_one() {
        // 0x01, not 0xAB: this record must take the NON-CHUNKED path, or it
        // never reaches the grouping and the mutant this test exists for
        // survives. The Go port's mirror of this test found that the hard way.
        let bad = entropy_smuggled_as_md1(0x01);
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MD1_SINGLE, &bad])),
            vec![1],
            "a non-chunked record is its own card; one decoding must not vouch for another"
        );
        assert_eq!(
            mdmk_unconfirmed(&recs(&[&bad, MD1_SINGLE])),
            vec![0],
            "and order must not decide it either"
        );
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MD1_SINGLE])),
            Vec::<usize>::new(),
            "the one that decodes is confirmed on its own"
        );
    }

    #[test]
    fn mk1_sets_are_walked_the_same_way() {
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MK1_A, MK1_B])),
            Vec::<usize>::new()
        );
        assert_eq!(mdmk_unconfirmed(&recs(&[MK1_A])), vec![0]);
        assert_eq!(mdmk_unconfirmed(&recs(&[MK1_LONE])), vec![0]);
        assert_eq!(
            mdmk_unconfirmed(&recs(&[MK1_A, MK1_B, MK1_LONE])),
            vec![2],
            "two mk1 cards, grouped apart by chunk_set_id"
        );
    }

    /// The fail-closed arm, which I had written off as unreachable until I tried
    /// to build an input for it. `validate_record` trims before validating and
    /// the decoders do not, so a record with a leading space classifies `MdMk`
    /// and then has no readable card identity at all. Unconfirmed is the only
    /// honest answer, and it is the one both walks give.
    #[test]
    fn a_record_whose_card_identity_cannot_be_read_is_unconfirmed() {
        let padded = format!(" {MD1_A}");
        assert_eq!(
            super::super::classify(&padded),
            Class::MdMk,
            "the premise: the classifier trims and the decoders do not"
        );
        assert!(
            md_codec::codex32::unwrap_string(&padded).is_err(),
            "…so nothing can read this record's chunk key"
        );
        assert_eq!(mdmk_unconfirmed(&recs(&[&padded])), vec![0]);
        assert!(
            crate::seal::record::decode_public_set(&[&padded]).is_err(),
            "and the frozen walk refuses it, which is the same answer"
        );
    }

    /// §12.6 is about `ClassMDMK` records and nothing else. A mnemonic is
    /// already secret by class and a `text:` record is already not; neither is
    /// this rule's business, and reporting them would double-count.
    #[test]
    fn records_of_other_classes_are_never_reported() {
        assert_eq!(
            mdmk_unconfirmed(&recs(&[SEED, encode_text("hi").as_str(), "ms1notacard"])),
            Vec::<usize>::new()
        );
        assert_eq!(mdmk_unconfirmed(&[]), Vec::<usize>::new());
    }

    /// The duplicated grouping, watched. `decode_public_set` refuses what this
    /// reports, so over a public-only record list the two must agree exactly:
    /// empty here iff `Ok` there. If the copy ever drifts, this fails rather
    /// than the device and the host quietly disagreeing about a card set.
    #[test]
    fn the_two_walks_agree_wherever_both_have_an_answer() {
        let smuggled = entropy_smuggled_as_md1(0xAB);
        let nc = entropy_smuggled_as_md1(0x01);
        let cases: Vec<Vec<&str>> = vec![
            vec![MD1_A],
            vec![MD1_A, MD1_B, MD1_C],
            vec![MD1_A, MD1_B, MD1_C, MD1_OTHER],
            vec![MD1_SINGLE],
            vec![MD1_SINGLE, &smuggled],
            vec![MD1_SINGLE, &nc],
            vec![&nc, MD1_SINGLE],
            vec![MK1_A, MK1_B],
            vec![MK1_A],
            vec![MK1_A, MK1_B, MD1_A, MD1_B, MD1_C],
            vec![MK1_A, MK1_B, MD1_SINGLE],
        ];
        let mut agreed_ok = 0;
        let mut agreed_err = 0;
        for c in cases {
            let sealable = crate::seal::record::decode_public_set(&c).is_ok();
            let confirmed = mdmk_unconfirmed(&recs(&c)).is_empty();
            assert_eq!(
                sealable, confirmed,
                "the two walks disagree about {c:?}: decode_public_set ok={sealable}, \
                 mdmk_unconfirmed empty={confirmed}"
            );
            if sealable {
                agreed_ok += 1;
            } else {
                agreed_err += 1;
            }
        }
        // Agreement on nothing but failures would be agreement by accident.
        assert!(
            agreed_ok >= 4 && agreed_err >= 3,
            "the comparison must exercise both answers: {agreed_ok} ok, {agreed_err} err"
        );
    }
}
