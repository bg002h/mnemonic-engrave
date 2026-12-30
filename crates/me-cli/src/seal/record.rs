//! Per-record validation, and the §6.3 card-set decode for the public section.

use crate::classify::{classify, Format};
use crate::validate::first_noncanonical;

/// §10.2.1a — the longest `codex32` secret the SeedHammer II can engrave.
///
/// Derived from `backup.EngraveSeedString`, which builds the seed plate's QR
/// from the UPPERCASED share at error-correction level M and refuses
/// `qrc.Size > 33`. Measured against the real encoder the boundary is exact and
/// sits between 90 and 91:
///
/// ```text
///  63–90  → QR size 33 → cuts
///  91–122 → QR size 37 → refused
/// 123–127 → QR size 41 → refused
/// ```
///
/// **This is a LITERAL here and cannot be re-derived in Rust — there is no QR
/// encoder in this crate.** The authority is the Go test
/// `TestEngraveableLimitIsDerivedFromTheRealQREncoder`
/// (`backup/engraveable_test.go` in the seedhammer fork), which re-runs
/// `qr.Encode(strings.ToUpper(s), qr.M)` against the real encoder and fails if
/// the boundary is no longer 90/91. If that test moves the number, this
/// constant moves with it. Two things can move it independently: the
/// `qrc.Size > 33` cap and the error-correction level — measured, at `qr.Q`
/// instead of `qr.M` the limit drops to 67, which is *below* ordinary
/// `EncodeMS1` output and would both reopen this defect and reject real seeds.
pub const MAX_ENGRAVEABLE_MS1_LEN: usize = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKind {
    /// md1 — wallet policy. Public.
    Md,
    /// mk1 — xpub + origin. Public.
    Mk,
    /// ms1 — the seed. Secret.
    Ms,
}

impl RecordKind {
    pub fn is_secret(self) -> bool {
        matches!(self, RecordKind::Ms)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecordError {
    NonCanonical {
        ch: char,
        pos: usize,
    },
    NotLowercase(usize),
    /// A BIP-39 mnemonic whose word separators the device cannot split on.
    ///
    /// A SEPARATE variant for the same reason as `MsTooLong`: this record is not
    /// unreadable, it is intact and spaced in a way the device's parser does not
    /// accept. Rendering it as §6.4's "payload unreadable" would tell an
    /// operator holding a perfectly good backup that it had been tampered with.
    NonCanonicalSpace(usize),
    /// A BIP-39 mnemonic that parses only after NFKD (a fullwidth or U+017F
    /// letter). The device parses the words as plain ASCII and refuses it.
    NonAsciiWord(usize),
    /// A seed phrase of another BIP-39 list; carries the language
    /// (`passphrase::other_language`).
    OtherLanguage(&'static str),
    Unclassifiable(String),
    Invalid(String),
    UndecodableSet(String),
    /// §10.2.1a — a `codex32` secret the engraver's seed plate cannot hold.
    ///
    /// A SEPARATE variant, not an `Invalid`, and that is the requirement rather
    /// than tidiness: §6.4 renders every other record failure to the operator as
    /// "payload unreadable", and this record is not unreadable — it is intact
    /// and too long to cut. Collapsing the two tells an operator with a
    /// perfectly good backup that it has been tampered with.
    MsTooLong(usize),
    /// A hashlock PREIMAGE plate (SPEC_ms_hashlock §1, kind byte `0x03`).
    ///
    /// A SEPARATE variant for the same reason as `MsTooLong`: the record is
    /// intact and its checksum is good — it is the wrong KIND, not corrupt —
    /// and `Invalid`'s "invalid record: {codec error}" handed the operator the
    /// raw `reserved-prefix byte was 0x03, expected 0x00` with no kind name and
    /// no guidance. `me sysw pack` named the kind from H0's first commit; this
    /// is the same diagnosis for `me seal`, the other verb that reaches
    /// `validate_record` (post-implementation review I-2).
    PreimagePlate,
    /// An ms1 single whose 4-character id and kind byte disagree
    /// (SPEC_ms_hashlock §1 rule 2, ruling L24): refused, never read by either
    /// field. `me seal` and `me sysw pack` both name it (R0 r0 fidelity M-3).
    TagKindMismatch,
}

impl std::fmt::Display for RecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecordError::NonCanonical { ch, pos } => write!(
                f,
                "non-canonical record: separator {ch:?} at byte {pos} — records must be \
                 unbroken. If this came from `mnemonic bundle`, re-run with --group-size 0: \
                 the default --group-size 5 emits a DISPLAY form the engraver cannot read."
            ),
            RecordError::NotLowercase(pos) => write!(
                f,
                "record has an uppercase character at byte {pos} — records must be lowercase, \
                 or the same wallet has two different public-data hashes (§6.4)"
            ),
            RecordError::NonCanonicalSpace(pos) => write!(
                f,
                "mnemonic has a non-canonical word separator at byte {pos} — words must be \
                 separated by exactly one ASCII space, with none leading or trailing. The \
                 device splits on a single space and would refuse this backup AFTER the ~31 s \
                 key derivation, reporting it as unreadable (§6.4). Re-run with the words \
                 single-spaced."
            ),
            RecordError::NonAsciiWord(pos) => write!(
                f,
                "record has a non-ASCII character at byte {pos} — BIP-39 English words are \
                 plain ASCII letters, and the machine refuses this record (§6.4)"
            ),
            RecordError::OtherLanguage(l) => {
                write!(
                    f,
                    "this is {}",
                    super::passphrase::other_language_sentence(l)
                )
            }
            RecordError::Unclassifiable(e) => write!(f, "unrecognised record: {e}"),
            RecordError::Invalid(e) => write!(f, "invalid record: {e}"),
            RecordError::UndecodableSet(e) => write!(
                f,
                "public records do not form a decodable card set: {e} — a BCH-valid string is \
                 not proof of a real wallet card (§6.3)"
            ),
            RecordError::MsTooLong(len) => write!(
                f,
                "this codex32 secret is {len} characters; the machine can engrave at most \
                 {MAX_ENGRAVEABLE_MS1_LEN} (§10.2.1a). The record is INTACT — it is too long \
                 to cut, not unreadable. `me seal` refuses it here so the device does not \
                 refuse it after a ~31 s key derivation."
            ),
            RecordError::TagKindMismatch => write!(
                f,
                "this ms1 string's 4-character id and kind byte disagree; it is refused rather \
                 than read by either field (SPEC_ms_hashlock §1 rule 2). A damaged or forged \
                 plate — re-encode it from the source rather than editing the string."
            ),
            RecordError::PreimagePlate => write!(
                f,
                "this record is a hashlock PREIMAGE plate (kind 0x03), not a seed record; \
                 this container cannot place one yet. A preimage backs a hashlock spend \
                 path, not a wallet — keep it with the policy it unlocks, and do not \
                 re-encode it as entropy."
            ),
        }
    }
}
impl std::error::Error for RecordError {}

/// Validate one record: canonical, lowercase, correct BCH checksum. Reports what
/// it is. Does NOT decode — see `decode_public_set`.
pub fn validate_record(s: &str) -> Result<RecordKind, RecordError> {
    let s = s.trim();
    if let Some((pos, ch)) = first_noncanonical(s) {
        return Err(RecordError::NonCanonical { ch, pos });
    }
    if let Some(pos) = s
        .char_indices()
        .find(|(_, c)| c.is_uppercase())
        .map(|(i, _)| i)
    {
        return Err(RecordError::NotLowercase(pos));
    }
    let fmt = classify(s).map_err(|e| RecordError::Unclassifiable(e.to_string()))?;
    match fmt {
        Format::Md => md_codec::codex32::unwrap_string(s)
            .map(|_| RecordKind::Md)
            .map_err(|e| RecordError::Invalid(e.to_string())),
        Format::Mk => {
            let d = mk_codec::string_layer::decode_string(s)
                .map_err(|e| RecordError::Invalid(e.to_string()))?;
            if d.corrections_applied != 0 {
                return Err(RecordError::Invalid(format!(
                    "not pristine: required {} BCH correction(s)",
                    d.corrections_applied
                )));
            }
            Ok(RecordKind::Mk)
        }
        Format::Mt => Err(RecordError::Invalid(
            "mt1 records belong to the systemwide container (`me sysw pack`), not the \
             frozen sealed payload"
                .into(),
        )),
        Format::Ms => {
            // R70: the version and the kind come before the length limits.
            if let Some(text) = ms1_unread(s) {
                return Err(RecordError::Invalid(text));
            }
            // §10.2.1a, and it MUST run BEFORE `ms_codec::decode`. The crate's
            // own length gate fires first otherwise, and it reports
            // `UnexpectedStringLength` — which renders through `Invalid`, i.e.
            // as §6.4's "payload unreadable". That is precisely the
            // misdiagnosis this rule exists to remove: the operator's backup is
            // intact, it is the plate that cannot hold it.
            //
            // GATED ON THE BIP-93 PARSE, not on the HRP alone, so `ms1` +
            // garbage is still reported as invalid rather than as too long.
            // That mirrors the device, where `Classify` reaches this check only
            // via `codex32.New`. The parse is attempted only once the length has
            // already failed, so the ordinary path allocates nothing extra.
            //
            // `Codex32String` derives `zeroize::ZeroizeOnDrop` and takes the
            // `String` by value, so the copy this makes IS scrubbed — on the
            // success path. On its error path the copy is zeroed when freed
            // (zero_free.rs, me's global allocator); a string that fails the
            // codex32 checksum is not a seed in any case.
            let len = s.chars().count();
            if len > MAX_ENGRAVEABLE_MS1_LEN
                && ms_codec::codex32::Codex32String::from_string(s.to_string()).is_ok()
            {
                return Err(RecordError::MsTooLong(len));
            }
            // ms_codec::decode, NOT decode_with_correction — a seed that needed
            // repair must be fixed at source, not engraved.
            //
            // H1b (SPEC_ms_hashlock §9, F-473): at ms-codec 0.8 the codec DECODES a
            // kind-0x03 string as `Payload::Preimage`. It is not a seed record and
            // `RecordKind::Ms` is never answered for it — the arm is on the SUCCESS
            // path. The error path keeps naming the kind for a codec that still
            // refuses the prefix (0.7 behaviour), so the diagnosis survives either
            // pin; `me seal` and `me sysw pack` both land here.
            match ms_codec::decode(s) {
                Ok((_, ms_codec::Payload::Preimage(_))) => Err(RecordError::PreimagePlate),
                Ok((_, ms_codec::Payload::Entr(_) | ms_codec::Payload::Mnem { .. })) => {
                    Ok(RecordKind::Ms)
                }
                // `Payload` is #[non_exhaustive]: a kind a future ms-codec minor
                // adds arrives HERE, silently, and must not be placed as a seed
                // until `me` has decided what it is. Refuse; the compiler cannot
                // warn (R0 r0 fidelity I-2).
                Ok(_) => Err(RecordError::Invalid(
                    "an ms1 payload kind this me does not know; refusing to place it as a seed"
                        .to_string(),
                )),
                Err(ms_codec::Error::TagKindMismatch { .. }) => Err(RecordError::TagKindMismatch),
                Err(e) => {
                    if preimage_plate(s) {
                        Err(RecordError::PreimagePlate)
                    } else {
                        Err(RecordError::Invalid(e.to_string()))
                    }
                }
            }
        }
    }
}

/// Is `s` a string BIP-93 itself accepts, that the constellation `ms1` PROFILE
/// does not?
///
/// The same two-layer parse `validate_record` uses above to tell `MsTooLong`
/// from `Invalid`, exposed so a refusal can name the layer that actually
/// refused. Constellation `ms1` is a two-gate profile *over* codex32 — the
/// string length must be in [`ms_codec::consts::VALID_STR_LENGTHS`] ∪
/// [`ms_codec::consts::VALID_MNEM_STR_LENGTHS`], and then the 4-character id
/// must be `entr` (a seed) or, since ms-codec 0.8, `hash` (a hashlock preimage
/// plate) — so plain BIP-93 secrets (48 and 74 characters) and BIP-93
/// *shares* are perfectly valid codex32 and still not records this tool can
/// place. Telling that operator "not an md1/mk1/ms1/mt1 string" is false on a
/// plain reading, and points at the classifier when the cause is the profile.
///
/// **HRP-gated, exactly like the `MsTooLong` check above.**
/// `Codex32String::from_string` pins no HRP, so without the `ms` gate a
/// BCH-valid `md1`/`mk1` would answer `true` here and earn a message about
/// seeds.
///
/// `Codex32String` derives `zeroize::ZeroizeOnDrop` and takes the `String` by
/// value, so the copy this makes IS scrubbed on the success path — the only
/// path that can return `true`. On the error path the copy is zeroed when
/// freed (zero_free.rs).
pub fn bip93_outside_the_profile(s: &str) -> bool {
    let s = s.trim();
    matches!(classify(s), Ok(Format::Ms))
        && ms_codec::codex32::Codex32String::from_string(s.to_string()).is_ok()
        && ms_codec::decode(s).is_err()
}

/// Is `s` an `ms`-HRP single whose 4-character id and kind byte disagree
/// (SPEC_ms_hashlock §1 rule 2, ruling L24)? Refused, never read by either
/// field; diagnosed by name on both host verbs (H1b). The HRP gate comes
/// first, as in its two siblings, so a non-`ms` string never reaches the codec.
pub fn id_kind_mismatch(s: &str) -> bool {
    let s = s.trim();
    matches!(classify(s), Ok(Format::Ms))
        && matches!(
            ms_codec::decode(s),
            Err(ms_codec::Error::TagKindMismatch { .. })
        )
}

/// The X length of a `0x03` single whose X is not 32 bytes, when the string
/// length sits in the profile's length sets. The codec names it itself under
/// `entr` or `hash`; under another id it stops at the id (R69) and reads no
/// content, so this container reads the kind byte, and such a string is named
/// as it was before (R70).
pub(crate) fn preimage_x_len(s: &str) -> Option<usize> {
    let s = s.trim();
    match ms_codec::decode(s) {
        Err(ms_codec::Error::PreimageLengthMismatch { got }) => Some(got),
        Err(
            ms_codec::Error::UnknownTag { .. } | ms_codec::Error::ReservedTagNotEmittedInV01 { .. },
        ) if ms_codec::consts::VALID_STR_LENGTHS.contains(&s.len())
            || ms_codec::consts::VALID_MNEM_STR_LENGTHS.contains(&s.len()) =>
        {
            unshared_kind_3(s).filter(|x| *x != 32)
        }
        _ => None,
    }
}

/// The X length of an UNSHARED single whose first payload byte is `0x03`.
/// BIP-93 layout: `ms1` + threshold char + 4-char id + share index; `0` and `s`
/// mean unshared.
fn unshared_kind_3(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let unshared = b.get(3).is_some_and(|c| *c == b'0')
        && b.get(8).is_some_and(|c| c.eq_ignore_ascii_case(&b's'));
    if !unshared {
        return None;
    }
    let c = ms_codec::codex32::Codex32String::from_string(s.to_string()).ok()?;
    let d = c.parts().data();
    (d.first() == Some(&0x03)).then(|| d.len() - 1)
}

/// The codec's sentence for an `ms1` under `entr` or `hash` whose version or
/// kind this release does not read (T1, T4), else `None` (R69, R70).
pub fn ms1_unread(s: &str) -> Option<String> {
    let s = s.trim();
    if !matches!(classify(s), Ok(Format::Ms)) {
        return None;
    }
    match ms_codec::decode(s) {
        Err(e @ (ms_codec::Error::UnknownVersion { .. } | ms_codec::Error::UnknownKind { .. })) => {
            Some(e.to_string())
        }
        _ => None,
    }
}

/// Is `s` a hashlock PREIMAGE plate — an `ms`-HRP, codex32-valid, UNSHARED
/// single whose kind byte is `0x03` (SPEC_ms_hashlock §1)? A well-formed plate
/// is 75 characters with id `hash`; a `0x03` single under any other id, or with
/// a wrong X length the codec can name (`PreimageLengthMismatch`, reached only
/// when the string length sits in the profile's length sets), is named the same
/// way, because the KIND is the prefix byte (the device's `codex32.IsPreimage`
/// tests the same shape); any other length is outside the profile. Pin-independent
/// (H1b, F-473): 0.7 refused the kind with `ReservedPrefixViolation { got: 3 }`,
/// 0.8 decodes it or names its length; both answer `true` here.
pub fn preimage_plate(s: &str) -> bool {
    let s = s.trim();
    if !matches!(classify(s), Ok(Format::Ms)) {
        return false;
    }
    // An id/kind MISMATCH is diagnosed separately (ruling L24), never as a plate.
    if id_kind_mismatch(s) {
        return false;
    }
    // A kind-0x03 single whose X is not 32 bytes is named as a plate too
    // (tests I-3).
    if preimage_x_len(s).is_some() {
        return true;
    }
    // The KIND is the prefix byte on an UNSHARED single with a 33-byte payload —
    // the same shape the device's `codex32.IsPreimage` tests (H0) — so a
    // malformed or mistagged 0x03 single is named the same way on both sides,
    // and a share or a plain 16..32-byte BIP-93 secret whose first byte happens
    // to be 0x03 is not.
    unshared_kind_3(s) == Some(32)
}

/// `preimage_plate` PLUS the id `hash` — the ADMISSION predicate (H6 §4.3,
/// ruling A7), and the Rust half of the device's `codex32.IsPreimagePlate`.
///
/// `preimage_plate` above stays the DIAGNOSTIC predicate behind the refusal
/// message, so a mistagged plate is still NAMED a preimage plate when it is
/// refused. This narrower one decides what `--pack-preimage` lets INTO a
/// payload the device will engrave from, and the id is the whole difference:
/// H0 could afford the wide kind-byte rule because a false positive was a
/// REFUSAL, while here a false positive routes a string into a flow that cuts
/// it onto steel under a band reading NOT A SEED. A plain BIP-93 33-byte
/// secret beginning `0x03` — roughly 1 in 256 of them — must not arrive.
pub fn preimage_plate_admissible(s: &str) -> bool {
    let s = s.trim();
    if !preimage_plate(s) {
        return false;
    }
    // BIP-93 layout: `ms1` + threshold char + 4-char id + share index.
    //
    // CASE-SENSITIVE, and that is the device's answer rather than a choice made
    // here: `codex32.IsPreimagePlate` reads the id out of `String.Split()` and
    // compares it to the literal `"hash"`, so the UPPERCASE spelling of a plate
    // -- the QR-alphanumeric form, which `preimage_plate` DOES name as a plate --
    // is refused on both sides. Section 5.3 hashes a record in its canonical
    // lowercase form, so an uppercase one is not the record it looks like.
    if s.as_bytes().get(4..8) != Some(b"hash".as_slice()) {
        return false;
    }
    // AND the payload must be a WELL-FORMED preimage: exactly 33 bytes
    // beginning 0x03. `preimage_plate` deliberately answers `true` for a
    // kind-0x03 single whose X is the wrong length (the codec's
    // `PreimageLengthMismatch`) so the DIAGNOSTIC names it, and the shipped
    // test `a_preimage_plate_is_named_not_misdiagnosed` carries such a row
    // under the id `hash`. Admitting it would put a 50-character string that
    // `DecodeMS1Preimage` refuses into a flow that engraves, so the ADMISSION
    // predicate asks the narrower question -- and this is the same shape the
    // device's `codex32.IsPreimage` already tests (`len(d) == 33 && d[0] ==
    // 0x03`), so the two sides agree by construction rather than by review.
    match ms_codec::codex32::Codex32String::from_string(s.to_string()) {
        Ok(c) => {
            let d = c.parts().data();
            d.len() == 33 && d[0] == 0x03
        }
        Err(_) => false,
    }
}

/// §6.3: every public record must belong to a card set that REASSEMBLES AND
/// DECODES. Records are chunks, so this is necessarily a whole-set operation —
/// a per-record decode rejects every legitimate payload.
///
/// **Group by `(HRP, chunk_set_id)`, NEVER by HRP alone.** A 2-of-3
/// `wsh-sortedmulti` wallet has THREE separate `mk1` cards and three `md1`
/// cards, each chunked independently. Lumping all six `mk1` records into one
/// group gives `received 6 chunks, header declares total_chunks = 2` — so HRP
/// grouping rejects **every multisig wallet**, which is the shape §6.4's
/// "why not 7" section exists to admit. Vectors D and E carry one card per HRP
/// and F is `pub_len = 0`, so nothing but vector G catches this.
///
/// A record that is NOT chunked is its own card and takes the single-string
/// path; neither path handles both forms (§6.3).
pub fn decode_public_set(records: &[&str]) -> Result<(), RecordError> {
    use std::collections::BTreeMap;
    // key: (hrp, chunk_set_id) — `None` csid means a non-chunked record, which
    // is its own card, so it gets a unique key via its index.
    let mut groups: BTreeMap<(char, Option<u32>, usize), Vec<&str>> = BTreeMap::new();
    for (i, r) in records.iter().enumerate() {
        let kind = validate_record(r)?;
        if kind.is_secret() {
            // Guarded by the caller (§6.3 forbids a secret in the public
            // section); reaching here is a caller bug, not a bad payload.
            return Err(RecordError::UndecodableSet(
                "a secret record cannot be in the public section".into(),
            ));
        }
        let (hrp, csid) = chunk_key(r, kind)?;
        let uniq = if csid.is_some() { 0 } else { i + 1 };
        groups.entry((hrp, csid, uniq)).or_default().push(r);
    }
    for ((hrp, csid, _), set) in groups {
        // Stringify INSIDE each arm: md_codec::Error and mk_codec::Error are
        // different types, so a match unifying them is E0308.
        let res: Result<(), String> = match (hrp, csid) {
            ('d', Some(_)) => md_codec::reassemble(&set)
                .map(|_| ())
                .map_err(|e| e.to_string()),
            ('d', None) => md_codec::decode_md1_string(set[0])
                .map(|_| ())
                .map_err(|e| e.to_string()),
            // R2/R6 (`design/agent-reports/impl-me-cli-csid-warning.md`):
            // the card just reassembled cleanly, so recompute-and-warn on a
            // stamped/derived chunk_set_id mismatch before it is discarded.
            // The mutation gate for THIS surface is deleting the
            // `warn_chunk_set_id_mismatch` line inside this closure.
            ('k', _) => mk_codec::decode(&set)
                .map(|card| {
                    crate::csid_warn::warn_chunk_set_id_mismatch(
                        crate::csid_warn::chunk_set_id_comparison(&set, &card),
                    )
                })
                .map_err(|e| e.to_string()),
            _ => unreachable!("secret records are refused above"),
        };
        res.map_err(|e| RecordError::UndecodableSet(format!("{hrp}-card: {e}")))?;
    }
    Ok(())
}

/// Card identity: the HRP discriminant plus the 20-bit chunk-set id, or `None`
/// when the record is not chunked (and is therefore its own card).
///
/// **Verified against the real crates on vector G's records** — both paths are
/// public and both distinguish chunked from single-string, which is also what
/// §6.3's non-chunked dispatch needs.
/// `pub(crate)` by operator ruling 2026-08-12, carving a VISIBILITY-ONLY
/// exception into decision 1's freeze on this module. `sysw` needs exactly this
/// grouping and had been forced to keep a second copy of it; two implementations
/// of one rule is the defect shape that already cost this module a silent
/// dropped-secret bug. Nothing about the body, the signature or the emitted
/// bytes changes, so Sealed Payload's behaviour cannot move.
pub(crate) fn chunk_key(s: &str, kind: RecordKind) -> Result<(char, Option<u32>), RecordError> {
    chunk_header(s, kind).map(|(hrp, h)| (hrp, h.map(|(csid, _, _)| csid)))
}

/// A chunk header's `(chunk_set_id, count, index)`.
pub(crate) type ChunkFields = (u32, u8, u8);

/// [`chunk_key`] with the rest of the chunk header: `(hrp, Some((chunk_set_id,
/// count, index)))` for a chunked string, `(hrp, None)` for a single-string
/// card. The run grouping of `[mdmk-decode]` (S1 §14d) needs the count to know
/// when a group is full and the index to name a card's first and last string.
/// `chunk_key` is this with the count and index dropped, so the two cannot
/// disagree about which strings group.
pub(crate) fn chunk_header(
    s: &str,
    kind: RecordKind,
) -> Result<(char, Option<ChunkFields>), RecordError> {
    use md_codec::bitstream::BitReader;
    use md_codec::ChunkHeader;
    use mk_codec::string_layer::{decode_string, StringLayerHeader};

    match kind {
        RecordKind::Md => {
            let (bytes, _bits) = md_codec::codex32::unwrap_string(s)
                .map_err(|e| RecordError::Invalid(e.to_string()))?;
            let mut r = BitReader::new(&bytes);
            // A non-chunked md1 fails the chunked-flag read; that is the signal,
            // not an error.
            Ok((
                'd',
                ChunkHeader::read(&mut r)
                    .ok()
                    .map(|h| (h.chunk_set_id, h.count, h.index)),
            ))
        }
        RecordKind::Mk => {
            let d = decode_string(s).map_err(|e| RecordError::Invalid(e.to_string()))?;
            let (h, _) = StringLayerHeader::from_5bit_symbols(d.data())
                .map_err(|e| RecordError::Invalid(e.to_string()))?;
            Ok((
                'k',
                match h {
                    StringLayerHeader::Chunked {
                        chunk_set_id,
                        total_chunks,
                        chunk_index,
                        ..
                    } => Some((chunk_set_id, total_chunks, chunk_index)),
                    StringLayerHeader::SingleString { .. } => None,
                    // StringLayerHeader is #[non_exhaustive], so this arm is
                    // MANDATORY — it will not compile without it. Fail closed: an
                    // unrecognised header variant on a security path must never be
                    // silently grouped with anything.
                    _ => {
                        return Err(RecordError::UndecodableSet(
                            "unrecognised mk1 string-layer header variant".into(),
                        ))
                    }
                },
            ))
        }
        RecordKind::Ms => unreachable!("secret records are refused by the caller"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MD1: [&str; 3] = [
        "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
        "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax",
        "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd",
    ];
    const MK1: [&str; 2] = [
        "mk1ppz63tpqpcqjvrskewdx5fvqqvzg3vs7mpf0rz2j43zpzpxk0rtjkqkhwreqp6hm7qnp3a8wdvtz6t2k4uxu6ykwxcp9vdpxd7sdwux59575",
        "mk1ppz63tppkeg9pdvqz5744004gvzecsknw6tu25yv3exfhkl6w5zm9e4t2h36myj6e4qn5gsqw9m3r",
    ];
    const MS1: &str = "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw";

    /// R70: an unread version is named before the length limit.
    #[test]
    fn versioning_me_ms1_unread_before_the_length_limit() {
        // 93 characters, version 1: longer than `MAX_ENGRAVEABLE_MS1_LEN`.
        let s = "ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqfudc74qfalc5u";
        assert!(s.len() > MAX_ENGRAVEABLE_MS1_LEN);
        assert!(
            matches!(validate_record(s), Err(RecordError::Invalid(t)) if t.starts_with("ms1 version 1 "))
        );
    }

    /// §10.2.1a boundary vectors — REAL BIP-93 codex32 secrets, generated in
    /// the seedhammer fork rather than hand-written:
    ///
    /// ```text
    /// head -c N /dev/zero | go run ./cmd/biptool seed -seedlen N -id entr
    /// ```
    ///
    /// N = 42, 43, 44, 63, 64 bytes → 90, 91, 93, 125, 127 characters.
    /// 92 is NOT constructible: a short code is `9 + ceil(8N/5) + 13` characters,
    /// which steps 90 → 91 → 93. 124 is in the dead zone between codex32's two
    /// length bands (short 48–93, long 125–127) and `Codex32String::from_string`
    /// rejects it outright, so it cannot exercise this rule at all.
    ///
    /// Each test that uses these asserts their length first — a mistyped vector
    /// must fail loudly, not silently stop testing the boundary.
    const MS1_90: &str =
        "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqutd7mdh2lc8h2";
    const MS1_91: &str =
        "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq2uk6ly9a0dmw4";
    const MS1_93: &str =
        "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqmtf88e60hz9eu";
    const MS1_125: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqt042k235w95p5rd";
    const MS1_127: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqmk6rc3gq4c88nvp";

    /// §10.2.1a: a `codex32` secret longer than the seed plate's QR can hold is
    /// refused, and refused with its OWN error — not `Invalid`, which is what
    /// §6.4 renders as "payload unreadable".
    #[test]
    fn refuses_an_ms1_longer_than_the_machine_can_engrave() {
        for (s, want) in [
            (MS1_91, 91usize),
            (MS1_93, 93),
            (MS1_125, 125),
            (MS1_127, 127),
        ] {
            assert_eq!(s.chars().count(), want, "vector is not {want} characters");
            assert_eq!(
                validate_record(s),
                Err(RecordError::MsTooLong(want)),
                "a {want}-character codex32 secret must be refused by §10.2.1a"
            );
        }
    }

    /// 90 characters is the LAST length `backup.EngraveSeedString` can cut, so
    /// §10.2.1a must not fire on it.
    ///
    /// **HONEST GAP, asserted rather than hidden.** This asserts *not
    /// `MsTooLong`*, not `Ok`. `ms-codec`'s accept set is the constellation ms1
    /// v0.1/v0.2 length set — `VALID_STR_LENGTHS` = [50, 56, 62, 69, 75] and
    /// `VALID_MNEM_STR_LENGTHS` = [51, 58, 64, 70, 77] — so it tops out at 77
    /// and no 90-character BIP-93 codex32 is a valid *constellation* record at
    /// all. `me` therefore still refuses this vector, for a separate,
    /// pre-existing reason that has nothing to do with plate geometry. The
    /// device's `codex32.New` has no such narrowing, which is why the Go test
    /// can — and does — assert outright admission at 90.
    #[test]
    fn does_not_fire_at_the_ninety_character_boundary() {
        assert_eq!(MS1_90.chars().count(), 90, "vector is not 90 characters");
        let got = validate_record(MS1_90);
        assert_ne!(
            got,
            Err(RecordError::MsTooLong(90)),
            "90 characters still cuts; §10.2.1a must not fire on it"
        );
        assert!(
            matches!(got, Err(RecordError::Invalid(_))),
            "expected ms-codec's own v0.1 length refusal, got {got:?}"
        );
    }

    /// The rejection MUST be distinguishable from "payload unreadable" (§6.4):
    /// the operator has to learn the record is too long to cut, not that their
    /// payload is corrupt. Length and classification are authenticated
    /// plaintext, so naming them leaks nothing.
    #[test]
    fn the_too_long_message_names_the_length_and_the_cap() {
        let msg = RecordError::MsTooLong(127).to_string();
        assert!(
            msg.contains("127"),
            "message must name the actual length: {msg}"
        );
        assert!(
            msg.contains(&MAX_ENGRAVEABLE_MS1_LEN.to_string()),
            "message must name the cap: {msg}"
        );
        assert!(
            msg.contains("engrave"),
            "message must say it is an engraving limit: {msg}"
        );
    }

    /// `ms1` ONLY — and only when the string really is a codex32 secret.
    /// `ms1` + garbage must still read as invalid, exactly as it does on the
    /// device, where `Classify` reaches the length check only through
    /// `codex32.New`.
    #[test]
    fn does_not_fire_on_a_long_non_codex32_ms1_string() {
        let junk: String = format!("ms1{}", "q".repeat(120));
        assert_eq!(junk.chars().count(), 123);
        assert!(
            !matches!(validate_record(&junk), Err(RecordError::MsTooLong(_))),
            "a string that is not valid codex32 is unreadable, not too long"
        );
    }

    /// `bip93_outside_the_profile` answers the question the refusal needs: is
    /// this BIP-93's string or the constellation's? BIP-93's own vectors are
    /// `true`; real constellation records are `false`.
    ///
    /// The 90-character row is the one that matters most — its id IS `entr`, so
    /// a predicate that only checked the tag would call it a constellation
    /// record and the message would blame the wrong gate.
    #[test]
    fn bip93_outside_the_profile_separates_bip93_from_the_constellation() {
        // BIP-93 test vectors 1, 4 and 3 (fork: codex32/codex32_test.go).
        for s in [
            "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
            "ms10leetsllhdmn9m42vcsamx24zrxgs3qrl7ahwvhw4fnzrhve25gvezzyqqtum9pgv99ycma",
            "ms13cashsllhdmn9m42vcsamx24zrxgs3qqjzqud4m0d6nln",
            MS1_90,
        ] {
            assert!(bip93_outside_the_profile(s), "valid BIP-93, not ms1: {s}");
        }
        // Real constellation records are inside the profile, by definition.
        for s in [MS1, "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"] {
            assert!(!bip93_outside_the_profile(s), "a constellation ms1: {s}");
        }
        // And a string BIP-93 itself refuses is not "outside the profile" — it
        // is not codex32 at all. Both spellings: a bad checksum from BIP-93's
        // own bad-checksum vectors, and `ms1` + filler.
        for s in [
            "ms10fauxsxxxxxxxxxxxxxxxxxxxxxxxxxxve740yyge2ghp",
            "ms1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        ] {
            assert!(!bip93_outside_the_profile(s), "not codex32 at all: {s}");
        }
    }

    /// It must never fire on a wallet-policy or xpub record.
    ///
    /// **What actually keeps `md1` out today is MEASURED here, not assumed**,
    /// because the measurement is the whole point: `md`/`mk` checksum under
    /// DIFFERENT BCH constants from BIP-93, so a real `md1` is not a codex32
    /// string at all and `Codex32String::from_string` rejects it. That makes
    /// the HRP gate look redundant — and is exactly why it stays. The day a
    /// codec change makes an `md1` parse as BIP-93, the first assertion below
    /// fires and names what the gate is holding back, instead of an operator
    /// getting a message about seeds for a wallet policy.
    #[test]
    fn bip93_outside_the_profile_never_fires_on_md_or_mk() {
        for s in MD1 {
            assert!(
                (48..94).contains(&s.chars().count()),
                "must be inside codex32's short band, or the rejection below is about \
                 LENGTH and asserts nothing about BCH: {s}"
            );
            assert!(
                ms_codec::codex32::Codex32String::from_string(s.to_string()).is_err(),
                "md1 now parses as BIP-93 — the HRP gate is the only thing left: {s}"
            );
        }
        for s in MD1.iter().chain(MK1.iter()) {
            assert!(!bip93_outside_the_profile(s), "not an ms1: {s}");
        }
    }

    /// Scope: `mdmkText` is deliberately NOT covered (§10.2.1a). md/mk records
    /// chunk, and their plates have variants; a long one is not the same
    /// hazard. Nothing here may start rejecting them by length.
    #[test]
    fn does_not_cover_md_or_mk_records() {
        // MK1[0] is over 90 characters and must still be admitted.
        assert!(MK1[0].chars().count() > MAX_ENGRAVEABLE_MS1_LEN);
        assert_eq!(validate_record(MK1[0]).unwrap(), RecordKind::Mk);
    }

    /// The constant is a LITERAL in Rust and this test says so.
    ///
    /// There is no QR encoder in this crate, so 90 cannot be re-derived here.
    /// The authority is the Go test
    /// `TestEngraveableLimitIsDerivedFromTheRealQREncoder`
    /// (`backup/engraveable_test.go`, seedhammer fork), which re-runs
    /// `qr.Encode(strings.ToUpper(s), qr.M)` and fails if the boundary is no
    /// longer 90/91. Measured there: at `qr.Q` the limit drops to 67.
    #[test]
    fn the_cap_is_a_literal_whose_authority_is_the_go_test() {
        assert_eq!(MAX_ENGRAVEABLE_MS1_LEN, 90);
    }

    #[test]
    fn classifies_each_record_kind() {
        assert_eq!(validate_record(MD1[0]).unwrap(), RecordKind::Md);
        assert_eq!(validate_record(MK1[0]).unwrap(), RecordKind::Mk);
        assert_eq!(validate_record(MS1).unwrap(), RecordKind::Ms);
    }

    /// THE round-3 Critical. `mnemonic bundle` prints --group-size 5 by default;
    /// codex32's inputChar has no mapping for 0x20, so the device classifies a
    /// spaced record as unknown. Refuse here — never strip, or the plate carries
    /// separators the BCH checksum never covered.
    #[test]
    fn refuses_space_grouped_and_hyphenated_records() {
        assert!(matches!(
            validate_record("md1fv9w jpqpqpm6"),
            Err(RecordError::NonCanonical { ch: ' ', .. })
        ));
        assert!(matches!(
            validate_record("md1fv9w-jpqpqpm6"),
            Err(RecordError::NonCanonical { ch: '-', .. })
        ));
    }

    /// §6.4: uppercase passes the BCH validators, so without this the same
    /// wallet has two spec-legal encodings and therefore two §6.6 hashes.
    #[test]
    fn refuses_uppercase_records() {
        assert!(matches!(
            validate_record(&MD1[0].to_uppercase()),
            Err(RecordError::NotLowercase(_))
        ));
    }

    #[test]
    fn refuses_corrupt_and_unknown_records() {
        let mut bad = MD1[0].to_string();
        let last = bad.pop().unwrap();
        bad.push(if last == 'q' { 'p' } else { 'q' });
        assert!(validate_record(&bad).is_err());
        assert!(validate_record("xx1qqqq").is_err());
    }

    /// §6.3: DECODE is per CARD SET, not per record. Records are CHUNKS —
    /// verified against the real crates:
    ///   md1 single chunk → "chunk set incomplete: got 1 chunks, expected 3"
    ///   mk1 single chunk → "received 1 chunks, header declares total_chunks = 2"
    /// A per-record decode would reject every legitimate payload.
    #[test]
    fn decodes_a_complete_card_set() {
        let all: Vec<&str> = MD1.iter().chain(MK1.iter()).copied().collect();
        assert!(
            decode_public_set(&all).is_ok(),
            "the full md1+mk1 set must decode"
        );
    }

    #[test]
    fn refuses_an_incomplete_card_set() {
        assert!(
            decode_public_set(&[MD1[0]]).is_err(),
            "one md1 chunk of three"
        );
        assert!(
            decode_public_set(&[MK1[0]]).is_err(),
            "one mk1 chunk of two"
        );
        assert!(
            decode_public_set(&MD1[..2]).is_err(),
            "two md1 chunks of three"
        );
    }

    /// The pristine-only rule for `mk1`: a string the BCH layer had to CORRECT
    /// must be refused, not silently repaired and engraved.
    ///
    /// This guard was uncovered — the mutation that deletes it survived the
    /// whole suite (Phase 2 Rust-side review). It is load-bearing for
    /// cross-implementation agreement: the device refuses a BCH-correctable
    /// `mk1` too, and a host that quietly accepted one would engrave a card the
    /// machine would not have produced from the same input.
    ///
    /// The test SEARCHES for a correctable corruption rather than hard-coding
    /// one, which makes it its own positive control: if no single-character
    /// change of the fixture is correctable, the search fails loudly instead of
    /// passing vacuously, and the vector — not the guard — is what needs
    /// attention.
    #[test]
    fn refuses_an_mk1_the_bch_layer_had_to_correct() {
        // bech32's charset, minus the four characters it excludes (1, b, i, o).
        const CHARSET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

        let base = MK1[0];
        assert!(
            validate_record(base).is_ok(),
            "control: the pristine fixture must validate before corrupting it"
        );

        let mut found = None;
        'outer: for pos in "mk1".len()..base.len() {
            for &c in CHARSET {
                let mut bytes = base.as_bytes().to_vec();
                if bytes[pos] == c {
                    continue;
                }
                bytes[pos] = c;
                let cand = String::from_utf8(bytes).expect("ascii substitution stays utf8");
                if let Ok(d) = mk_codec::string_layer::decode_string(&cand) {
                    if d.corrections_applied != 0 {
                        found = Some((cand, d.corrections_applied));
                        break 'outer;
                    }
                }
            }
        }

        let (corrupted, n) = found.expect(
            "no single-character corruption of MK1[0] was BCH-correctable -- the search \
             found nothing, so this test proves nothing about the guard",
        );
        assert!(n > 0, "the search must have found a CORRECTED decode");

        match validate_record(&corrupted) {
            Err(RecordError::Invalid(msg)) => assert!(
                msg.contains("not pristine"),
                "refused, but not as a pristineness failure: {msg}"
            ),
            other => panic!(
                "an mk1 needing {n} BCH correction(s) was not refused: {other:?} -- \
                 the host would engrave a card the device rejects"
            ),
        }
    }

    /// The §6.3 smuggling case: arbitrary bytes wrapped in a BCH-valid md1.
    /// `ValidMD` passes it; the decode must not.
    #[test]
    fn refuses_a_bch_valid_but_undecodable_record() {
        const SMUGGLED: &str =
            "md1qqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0sdmjzeptm5fdk0";
        assert!(
            validate_record(SMUGGLED).is_ok(),
            "BCH layer accepts it — that is the point"
        );
        assert!(
            decode_public_set(&[SMUGGLED]).is_err(),
            "decode must reject it"
        );
    }
}
