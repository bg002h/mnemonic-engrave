//! The systemwide payload container — SPEC_systemwide_payloads.
//!
//! Separate from [`crate::seal`] on purpose, and the separation is the design:
//! the operator froze Sealed Payload (spec decision 1), so widening the format
//! it depends on would unfreeze it through the back door. Two containers, two
//! magics, two flash regions a megabyte apart, no shared state.
//!
//! What IS shared is deliberate and narrow: `seal::crypto` for PBKDF2 and
//! AES-256-GCM, and `seal::passphrase::normalise`, because spec §8a requires
//! host and device to produce byte-identical KDF input and a second
//! normalisation would be a second answer to that question.

pub mod advice;
pub mod composer_records;
pub mod coverage;
/// `--expect <kinds>` -- §6g's assertion that a container holds what the
/// operator believes it holds.
pub mod expect;
pub mod identity;
pub mod mr;
pub mod mt;
pub mod overwrite;
pub mod passphrase;
pub mod pubhash;
pub mod record;
mod script;
pub mod text_secret;
pub mod tx;
pub mod vectors;
pub mod wire;

use zeroize::Zeroizing;

/// `[cliff]` — SPEC_systemwide_payloads §12.1.
///
/// Five or more whitespace-separated tokens, every one a BIP-39 English
/// wordlist entry. A pure function of the normalised string, so host and device
/// agree with no shared state and nothing attacker-controlled.
///
/// **A SPEED BUMP, NOT A STRENGTH MEASURE.** `abandon` five times is five
/// wordlist tokens, zero entropy, and above it. That is deliberate: these
/// programs are the lower-assurance branch.
///
/// It lives here rather than in `seal` because `seal`'s passphrase rules are
/// frozen and this is a different container's rule.
pub fn cliff_above(normalised: &str) -> bool {
    let mut n = 0usize;
    for tok in normalised.split_whitespace() {
        if bip39::Language::English.find_word(tok).is_none() {
            return false;
        }
        n += 1;
    }
    n >= 5
}

/// A payload's records, split the way the container stores them.
#[derive(Debug, Default)]
pub struct Payload {
    /// Cleartext on the wire, whatever their class. In an UNSEALED payload this
    /// is everything; in a sealed one it is the non-secret records.
    pub public: Vec<String>,
    /// Encrypted. Empty in an unsealed payload.
    pub secret: Vec<Zeroizing<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SyswError {
    /// A container's header (or `bound`) is malformed. Read from an input,
    /// so INVALID, including an out-of-range iteration count in a header.
    Wire(wire::WireError),
    /// `pack`'s `iterations` ARGUMENT is out of range: a setting, so USAGE.
    /// Kept apart from `Wire(Iterations)`, which is a header that was READ.
    Iterations(u32),
    /// A record `classify` cannot place. Fails CLOSED: better refused at
    /// creation with a name than mis-filed into the wrong section.
    ///
    /// Carries WHY, because [`classify`] returns `Unknown` for two unrelated
    /// situations and the operator's next move differs completely between them.
    /// A single message naming only one of them sent the reader looking at the
    /// wrong thing — found writing the Load Payload journey, where a `pass:`
    /// record with a plain-text body was refused with a sentence about
    /// descriptors and addresses.
    Unclassifiable(usize, UnknownReason),
    /// Sections exceed what the region can hold.
    TooLarge(usize),
    /// A second VALID `now:` record, at this index; the payload-wide rule
    /// (§6a) is enforced where the whole payload is seen.
    SecondNow(usize),
    /// An AEAD failure while SEALING, with a key `pack` derived itself: a bug.
    /// The OPEN side has its own variant, [`SyswError::OpenFailed`].
    Crypto,
    /// [`open`] was handed NO passphrase for a sealed container: the
    /// passphrase is missing, not wrong (the name predates [`SyswError::OpenFailed`];
    /// a wrong one is `OpenFailed`). Only `open` raises it; `pack` never does.
    /// INVALID (2): the call's input is incomplete.
    PassphraseMismatch,
    /// [`open`]: the tag did not verify under the passphrase given. AEAD cannot
    /// tell a wrong passphrase from a tampered container, so this is the one
    /// answer for both.
    OpenFailed,
    /// The passphrase normalises to nothing. Not a strength judgement — the
    /// DEVICE reads an empty passphrase as "none supplied", so such a payload
    /// could never be opened on the machine it is for.
    EmptyPassphrase,
    /// A token the device's keyboard cannot produce. Same class as
    /// [`SyswError::EmptyPassphrase`]: not about strength, about whether the
    /// resulting payload can ever be opened on the machine it is for. Carries
    /// the first offending word's position (from 1) so the operator is told
    /// WHICH word to change, never the word: it is part of a passphrase
    /// (me-sysw-passphrase-nonword-echo).
    NotEnterableOnDevice(usize),
    /// Normalised passphrase longer than `[passphrase-bounds]` (§12.5) allows.
    PassphraseTooLong(usize),
    /// More words than the device's passphrase entry has slots
    /// (`wire::WORDS_MAX`); carries the count.
    PassphraseTooManyWords(usize),
    NotUtf8,
    /// An mr1 set that breaks S1 §14c (or an mr1 card split by another record).
    MrSet(mr::Refusal),
    /// A `parent:` record, at this index, that proves no empty input of a transaction
    /// in the payload.
    ParentNotNeeded(usize),
    /// A record that classifies `Preimage` or `Phrase` in a payload that did
    /// not pass `--pack-preimage` (H6 §3.2 item 2, §8.1.1).
    ///
    /// NOT an `Unclassifiable`: the record is perfectly well understood. The
    /// class rides along so the message can name which carrier it was.
    PreimageNotAdmitted(usize, record::Class),
    /// A `phrase:` record, at this index, whose phrase is this many hex
    /// characters, the width of a digest, in a payload that did not pass
    /// `--phrase-looks-like-digest-ok` (F-677; `ms hashlock`'s F-539 stop).
    /// Carries the width, never the phrase: the phrase is SECRET.
    PhraseLooksLikeDigest(usize, usize),
    /// A record that classifies but whose SPELLING is not the one `pack` would
    /// write (FIX_me_admission_canonical; SPEC §5.3.3). Carries the index and
    /// which rule, never any content of the record.
    NotCanonical(usize, Spelling),
}

impl SyswError {
    /// The exit code (`SPEC_constellation_exit_codes.md` §3), by its ordered
    /// tests. Exhaustive on purpose (R13): a new variant, or a new
    /// [`UnknownReason`], does not compile until it is classified.
    ///
    /// - USAGE (64): an `--iterations` value out of range -- a setting.
    /// - REFUSED (8): a refusal a flag waives -- a preimage carrier (`--pack-preimage`), a digest-shaped phrase
    ///   (`--phrase-looks-like-digest-ok`).
    /// - INTERNAL (101): states `pack` cannot reach with a passphrase it built
    ///   itself (an AEAD failure while SEALING, a sealing/passphrase mismatch).
    /// - INVALID (2): everything else -- the input is wrong for this verb
    ///   whatever the flags.
    pub fn exit_code(&self) -> u8 {
        use mnemonic_io_lib::exit;
        match self {
            SyswError::Iterations(_) => exit::USAGE,
            SyswError::Wire(
                wire::WireError::Iterations(_)
                | wire::WireError::TooShort(_)
                | wire::WireError::BadMagic
                | wire::WireError::UnknownVersion(_)
                | wire::WireError::UnknownKdf(_)
                | wire::WireError::UnknownAead(_)
                | wire::WireError::ReservedBits
                | wire::WireError::UnsealedField(_)
                | wire::WireError::SectionTooLong,
            ) => exit::INVALID,
            SyswError::Unclassifiable(_, reason) => match reason {
                UnknownReason::UnsignedInputs(_)
                | UnknownReason::NonHexBody(_)
                | UnknownReason::NotATransaction(_)
                | UnknownReason::NotAParent(_)
                | UnknownReason::Bip93OutsideTheProfile(_)
                | UnknownReason::PreimagePlate { .. }
                | UnknownReason::TagKindMismatch
                | UnknownReason::Ms1Unread(_)
                | UnknownReason::OtherLanguage(_)
                | UnknownReason::WrongChecksum(_)
                | UnknownReason::Unrecognised
                | UnknownReason::Composer(_)
                | UnknownReason::Mr(_) => exit::INVALID,
            },
            SyswError::PreimageNotAdmitted(..) | SyswError::PhraseLooksLikeDigest(..) => {
                exit::REFUSED
            }
            SyswError::Crypto => exit::INTERNAL,
            // The OPEN side (library API only; no `me` verb opens). An AEAD
            // failure is NO (1, test 4) whether the passphrase was wrong OR the
            // ciphertext or authenticated header was altered: the tag cannot
            // tell the two apart, nothing is released either way, and the
            // message names both. A sealed container handed no passphrase is an
            // incomplete input (2, test 6).
            SyswError::OpenFailed => exit::NO,
            SyswError::PassphraseMismatch => exit::INVALID,
            SyswError::TooLarge(_)
            | SyswError::SecondNow(_)
            | SyswError::ParentNotNeeded(_)
            | SyswError::EmptyPassphrase
            | SyswError::NotEnterableOnDevice(_)
            | SyswError::PassphraseTooLong(_)
            | SyswError::PassphraseTooManyWords(_)
            | SyswError::NotUtf8
            | SyswError::MrSet(_)
            | SyswError::NotCanonical(..) => exit::INVALID,
        }
    }
}

/// Which spelling rule (SPEC §5.3.3) refused a record. First match wins, in
/// declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spelling {
    /// The record contains LF or CR.
    LineBreak,
    /// The record begins or ends with whitespace (`char::is_whitespace`).
    Padding,
    /// A BIP-39 mnemonic whose words are not separated by single U+0020.
    MnemonicSeparator,
    /// A `text:` or `pass:` record whose body does not decode to UTF-8; carries
    /// the prefix.
    NotUtf8Body(&'static str),
    /// A `text:` record with a rune the device's plate font lacks
    /// ([`record::plate_has_glyph`]); carries that rune's place in the text,
    /// counted in characters from 1, and never the rune.
    NoPlateGlyph(usize),
    /// A `text:` record whose text is empty or holds only spaces and line
    /// breaks: the plate would stay blank.
    BlankText,
}

/// The 4-character id of a kind-`0x03` record, as far as admission cares.
///
/// Three states rather than a boolean because the refusal must distinguish two
/// different mistakes: an id that is not `hash` at all (the §4.3 collision
/// case, where a 33-byte BIP-93 seed backup can look exactly like a plate), and
/// `hash` written in another case — the QR-alphanumeric spelling, which is the
/// SAME string to bech32 but not the canonical lowercase form §5.3 hashes. Told
/// the first thing, the second operator re-encodes a string they only needed to
/// lowercase (F-504).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreimageId {
    /// Exactly `hash`, the canonical spelling.
    Hash,
    /// `hash` in another case, e.g. `HASH`.
    HashOtherCase,
    /// Any other 4 characters.
    Other,
}

/// Why [`classify`] could not place a record.
///
/// Carries NO operator data, and that is load-bearing rather than tidy: the
/// record that most often lands here is a `pass:` one, whose body IS the
/// passphrase. An error message is the last place it may appear — stderr is
/// logged, scrolled back and pasted into bug reports. Only the reserved prefix
/// is named, and that is a compile-time constant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnknownReason {
    /// A reserved prefix (`text:` / `pass:` / `tx:`) whose body is not
    /// lowercase hex. The prefixes are RESERVED, so this is refused rather
    /// than demoted to free text — see [`record`]'s module docs for why the
    /// bodies are encoded.
    NonHexBody(&'static str),
    /// A `tx:` body that IS hex but does not parse as one serialized Bitcoin
    /// transaction. Carries the structural reason — which names no operator
    /// data, only a shape.
    NotATransaction(tx::TxError),
    /// A `parent:` body that is hex and not one transaction without witnesses.
    NotAParent(tx::ParentError),
    /// A `tx:` body that parses as a transaction but has an input carrying no
    /// signature ([`tx::TxSummary::every_input_signed`]) — it is unsigned, or
    /// its signatures were stripped. **The txid is unchanged by stripping**, so this is the
    /// only signal there is, and a plate cut from such a body can never be
    /// broadcast.
    ///
    /// Carries the failing INPUT indices. They name no operator data — an
    /// input's position in a serialization the operator already holds — and a
    /// refusal that says only "an input is unsigned" gives them nothing to
    /// look at.
    UnsignedInputs(Vec<usize>),
    /// A string BIP-93 itself parses — correct codex32 checksum, HRP `ms` — that
    /// the constellation `ms1` PROFILE refuses. Carries the character length.
    ///
    /// **A separate variant because [`Unrecognised`]'s message is FALSE here on
    /// a plain reading.** It says "not an md1/mk1/ms1/mt1 string", and this
    /// string *is* an `ms1` string — just not a constellation one. `ms1` is a
    /// two-gate profile over codex32 (a length in the profile's own sets, then
    /// the 4-character id `entr` for a seed or `hash` for a hashlock preimage
    /// plate), so plain BIP-93 secrets at 48 and 74
    /// characters, and every BIP-93 *share*, land here. Pointing that operator
    /// at the classifier costs them the hour it takes to work out that the
    /// classifier was never the cause.
    ///
    /// The length is SHAPE, not content — the same thing
    /// [`crate::seal::record::RecordError::MsTooLong`] already names — and it is
    /// the one number that tells the operator which of the two gates they hit.
    ///
    /// [`Unrecognised`]: UnknownReason::Unrecognised
    Bip93OutsideTheProfile(usize),
    /// A string of the hashlock PREIMAGE kind (SPEC_ms_hashlock §1, kind
    /// `0x03`): inside the profile's lengths, refused for its KIND. Named so
    /// the operator is not told to "re-encode the entropy as `ms1`" — the
    /// string is a constellation record, just not one this container places
    /// yet (H0, §9).
    ///
    /// Carries WHICH conjuncts of the admission shape failed, so the refusal
    /// can state each fault it actually found (F-503: the text claimed the id
    /// was not `hash` for a string whose id WAS `hash` and whose X was 16
    /// bytes; F-504: and it said the same of the UPPERCASE spelling, whose id
    /// is `hash` in another case, while offering a collision sentence true only
    /// of a 33-byte payload).
    ///
    /// `id` is read from bytes 4..8 of the trimmed record; `x_len` is `Some(n)`
    /// when the codec refused the payload as `PreimageLengthMismatch { got: n }`
    /// (an X of `n` bytes, not 32) and `None` when the payload is a well-formed
    /// 33-byte kind. `PreimageId::Hash` with `x_len: None` cannot occur here:
    /// that string is admissible and never reaches this reason.
    PreimagePlate {
        id: PreimageId,
        x_len: Option<usize>,
    },
    /// An ms1 string whose 4-character id and kind byte disagree (SPEC_ms_hashlock
    /// §1 rule 2, `TagKindMismatch`, ruling L24 — refused, never read by either
    /// field). Damaged or forged: re-encode from the source rather than editing.
    TagKindMismatch,
    /// An `ms1` whose version or kind this release does not read. Carries the
    /// codec's sentence, which names no operator data.
    Ms1Unread(String),
    /// A checksum-valid seed phrase of another BIP-39 list. Carries the
    /// language, never a word.
    OtherLanguage(&'static str),
    /// Words of the English BIP-39 list, as many as a seed phrase has, whose
    /// checksum does not hold. Carries how many, never a word.
    WrongChecksum(usize),
    /// No reserved prefix, not a BIP-39 mnemonic, and not a constellation
    /// string. This is the case the address gap belongs to — and, since S2,
    /// the case a descriptor `me` REFUSES lands in: the descriptor arm places
    /// only what §4.7 admits, so an inadmissible one still falls through here.
    Unrecognised,
    /// One of the composer's three prefixes with a body that fails §6a; the
    /// error carries which class and, for `key:`, the detail.
    Composer(composer_records::ComposerRecordError),
    /// An `mr1` candidate that failed S1 §14b, with the facts its sentence
    /// names (§14g: `{n}` and `{p}`). An mr1 string is public, so carrying its
    /// first four characters leaks nothing.
    Mr(MrFailure),
}

/// Which §14b check an mr1 candidate failed, and the two facts a sentence reads
/// off the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MrFailure {
    pub reason: mr::MrReason,
    /// The record's length in characters (`{n}`).
    pub len: usize,
    /// The record's first 4 characters (`{p}`).
    pub prefix: String,
}

/// Which reason applies, decided where the record is still in hand.
fn unknown_reason(record: &str, parents: &tx::Parents) -> UnknownReason {
    // S1 §14b: an mr1 candidate that failed the string rule is `Unknown` with
    // that rule's reason. No other arm below can claim an `mr1` record.
    if mr::is_candidate(record) {
        if let Err(reason) = mr::check_string(record) {
            let t = record.trim();
            return UnknownReason::Mr(MrFailure {
                reason,
                len: t.chars().count(),
                prefix: t.chars().take(4).collect(),
            });
        }
    }
    if record.starts_with(record::TX_PREFIX) {
        return match record::decode_body(record) {
            Err(_) => UnknownReason::NonHexBody(record::TX_PREFIX),
            Ok(b) => match tx::parse(&b) {
                Err(e) => UnknownReason::NotATransaction(e),
                // It parsed, so the refusal was the signature predicate.
                Ok(mut t) => {
                    parents.settle(&mut t);
                    UnknownReason::UnsignedInputs(t.unsigned_inputs)
                }
            },
        };
    }
    if record.starts_with(record::PARENT_PREFIX) {
        return match record::decode_body(record).map(|b| tx::parent(&b)) {
            Err(_) => UnknownReason::NonHexBody(record::PARENT_PREFIX),
            Ok(Err(e)) => UnknownReason::NotAParent(e),
            // classify refused it, so this cannot be reached; keep a total answer.
            Ok(Ok(_)) => UnknownReason::Unrecognised,
        };
    }
    if let Some(Err(e)) = composer_records::parse(record) {
        return UnknownReason::Composer(e);
    }
    for prefix in [record::PASS_PREFIX, record::TEXT_PREFIX] {
        if record.starts_with(prefix) {
            return UnknownReason::NonHexBody(prefix);
        }
    }
    // The PROFILE gate, not the classifier. Last, because it is the narrowest
    // question asked here and the only one that re-parses; every arm above is a
    // prefix test on a record this one cannot match (an `ms1` string carries no
    // reserved prefix).
    // Before the profile arm: a preimage plate is INSIDE the profile's lengths
    // and would otherwise be reported as outside them (H0, SPEC_ms_hashlock §9).
    // Before the preimage and profile arms: a mismatch is inside the profile's
    // lengths and is neither a plate nor outside the profile (H1b, ruling L24).
    // The HRP gate lives in the helper, as in its two siblings (fidelity N-1).
    // R69, R70: before the preimage check and the length limits.
    if let Some(text) = crate::seal::record::ms1_unread(record) {
        return UnknownReason::Ms1Unread(text);
    }
    if crate::seal::record::id_kind_mismatch(record) {
        return UnknownReason::TagKindMismatch;
    }
    if crate::seal::record::preimage_plate(record) {
        let trimmed = record.trim();
        let id = match trimmed.as_bytes().get(4..8) {
            Some(b"hash") => PreimageId::Hash,
            Some(b) if b.eq_ignore_ascii_case(b"hash") => PreimageId::HashOtherCase,
            _ => PreimageId::Other,
        };
        let x_len = crate::seal::record::preimage_x_len(trimmed);
        return UnknownReason::PreimagePlate { id, x_len };
    }
    if crate::seal::record::bip93_outside_the_profile(record) {
        return UnknownReason::Bip93OutsideTheProfile(record.trim().chars().count());
    }
    if let Some(language) = crate::seal::passphrase::other_language(record) {
        return UnknownReason::OtherLanguage(language);
    }
    if let Some(words) = crate::seal::passphrase::wrong_checksum(record) {
        return UnknownReason::WrongChecksum(words);
    }
    UnknownReason::Unrecognised
}

/// What the packer will admit that strict classification would not.
///
/// **It does not reach transactions** (ruling 2026-12-27): one with an input that is not
/// fully signed is refused, with no way round.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Admission {
    /// Admit a hashlock PREIMAGE into this payload: an `ms1` kind-`0x03` plate
    /// string, or a `phrase:` record.
    ///
    /// It gates ADMISSION, never CLASSIFICATION (H6 §3.2). Both are BEARER
    /// material — whoever holds the preimage can spend any key-less hashlock
    /// path it unlocks — so admission is explicit, exactly as `--seal-secret`
    /// makes encrypting seed material explicit. It is NOT `--seal-secret` and
    /// the two do not substitute.
    pub pack_preimage: bool,
    /// Admit a `phrase:` record whose phrase LOOKS LIKE a digest in hex
    /// (F-677): exactly 40 or 64 hex characters, `ms hashlock`'s F-539 rule
    /// ([`ms_codec::hashlock::looks_like_digest`]) and its override's name.
    ///
    /// Without it such a record stops at admission. Hashing it commits the
    /// wallet to the ASCII of those characters, not to the digest they spell,
    /// so an operator who pasted a digest would hold a preimage they do not
    /// know they hold. It is a confirmation, not a wall (operator ruling
    /// 2026-09-16): an all-hex phrase someone really chose still packs.
    pub phrase_looks_like_digest_ok: bool,
}

/// Which section a record belongs in.
///
/// **Address is deliberately absent**, and this is a known limitation rather
/// than an oversight: classifying one needs an address decoder, which is not a
/// dependency of this crate. An unclassifiable record is REFUSED at pack time
/// with its index, so the failure is a named error at creation rather than a
/// mis-filed secret.
///
/// Of a `tx:` record alone. One whose empty input a `parent:` record of the same payload
/// explains is `Unknown` here: [`classify_beside`] is asked where the payload is known.
pub fn classify(record: &str) -> record::Class {
    classify_beside(record, &tx::Parents::default())
}

/// [`classify`] of a record beside the `parent:` records of its payload.
pub fn classify_beside(record: &str, parents: &tx::Parents) -> record::Class {
    use record::Class;
    if record.starts_with(record::TX_PREFIX) {
        // Reserved, like text:/pass: -- and admission requires the body to
        // PARSE as a transaction, so the prefix cannot smuggle arbitrary
        // bytes into a non-secret class.
        return match record::decode_body(record) {
            // A `tx:` record must parse AND carry a signature on every input.
            // The signature check is not fastidiousness: a witness-stripped
            // transaction has the SAME TXID as the honest one it came from, so
            // it passes every identifier comparison an operator can make — and
            // a plate cut from it can never be broadcast. See `tx::TxSummary`.
            Ok(b) => match tx::parse(&b) {
                Ok(mut t) => {
                    parents.settle(&mut t);
                    if t.every_input_signed {
                        Class::Tx
                    } else {
                        Class::Unknown
                    }
                }
                _ => Class::Unknown,
            },
            _ => Class::Unknown,
        };
    }
    if record.starts_with(record::PARENT_PREFIX) {
        return match record::decode_body(record).map(|b| tx::parent(&b)) {
            Ok(Ok(_)) => Class::Parent,
            _ => Class::Unknown,
        };
    }
    if record.starts_with(record::PASS_PREFIX) {
        return if record::decode_body(record).is_ok() {
            Class::Passphrase
        } else {
            Class::Unknown
        };
    }
    if record.starts_with(record::TEXT_PREFIX) {
        return if record::decode_body(record).is_ok() {
            Class::FreeText
        } else {
            Class::Unknown
        };
    }
    if let Some(parsed) = composer_records::parse(record) {
        return match parsed {
            Ok(composer_records::ComposerRecord::Key(_)) => Class::Key,
            Ok(composer_records::ComposerRecord::Hash(_)) => Class::Hash,
            Ok(composer_records::ComposerRecord::Now { .. }) => Class::Now,
            Ok(composer_records::ComposerRecord::Phrase(_)) => Class::Phrase,
            Err(_) => Class::Unknown,
        };
    }
    if bip39::Mnemonic::parse_in_normalized(bip39::Language::English, record).is_ok() {
        return Class::Mnemonic;
    }
    // Before validate_record: mt1's HRP is unknown to seal's validator, and
    // the strict check is self-contained.
    if mt::valid_mt(record) {
        return Class::Mt;
    }
    // S1 §14b: directly after the mt1 arm. No earlier arm can match an mr1
    // string, so no record changes class. A candidate that fails the rule is
    // `Unknown` with its reason (`unknown_reason`), never `Unrecognised`.
    if mr::is_candidate(record) {
        return if mr::check_string(record).is_ok() {
            Class::Mr
        } else {
            Class::Unknown
        };
    }
    // H6 §3.2 item 1: CLASSIFICATION IS UNCONDITIONAL. A preimage plate is a
    // preimage plate whatever the admission, exactly as a `key:` record is a
    // key record — the flag is not a parameter of what a record IS. That is
    // what lets `decide_sealing` stay byte-unchanged on the strict classifier
    // and still seal a payload holding one, and what keeps ONE truth per
    // corpus row for the device's lockstep test.
    //
    // The predicate is `preimage_plate_admissible`, not `preimage_plate`: the
    // wider one stays the DIAGNOSTIC behind the refusal message, so a kind-0x03
    // single under an id outside {entr, hash} is still NAMED a preimage plate
    // when it is refused and is still not admitted.
    if crate::seal::record::preimage_plate_admissible(record) {
        return Class::Preimage;
    }
    match crate::seal::record::validate_record(record) {
        Ok(crate::seal::record::RecordKind::Ms) => Class::Codex32Secret,
        Ok(_) => Class::MdMk,
        // SPEC_descriptor_input.md §5.2, and it is the LAST arm: only what fell
        // through to `Unknown` can move, so no record any earlier arm placed
        // changes class.
        //
        // The predicate is `descriptor::host_admits` rather than a second
        // reading of §5.2 — the same function §7's `host_admits` column is
        // asserted against row by row, so what `me` PACKS as a descriptor and
        // what `me` CLASSIFIES as one cannot drift. It is NOT "the cascade
        // parses it": the cascade parses `multi`, which conjunct 1 refuses
        // permanently.
        Err(_) if crate::descriptor::host_admits(record) => Class::Descriptor,
        Err(_) => Class::Unknown,
    }
}

/// Build a container. `passphrase` `None` produces the unsealed variant.
///
/// The AAD is `header ‖ public section` — EPD §6.1a, and spec §5.4 states it for
/// this container explicitly rather than by reference. Binding only the
/// ciphertext's own framing would let an attacker swap a public record for one
/// encoding THEIR xpub, with the tag still verifying, and the operator would
/// engrave a steel backup of a wallet they do not control.
pub fn pack(
    records: Vec<String>,
    passphrase: Option<&str>,
    iterations: u32,
) -> Result<Vec<u8>, SyswError> {
    pack_with(records, passphrase, iterations, Admission::default())
}

/// [`pack`] under a stated [`Admission`].
pub fn pack_with(
    records: Vec<String>,
    passphrase: Option<&str>,
    iterations: u32,
    adm: Admission,
) -> Result<Vec<u8>, SyswError> {
    let mut salt = [0u8; wire::SALT_LEN];
    let mut iv = [0u8; wire::IV_LEN];
    rand::RngCore::fill_bytes(&mut rand::rng(), &mut salt);
    rand::RngCore::fill_bytes(&mut rand::rng(), &mut iv);
    pack_deterministic_with(records, passphrase, iterations, salt, iv, adm)
}

/// [`pack`] with the randomness supplied, so a fixture can be a fixture.
///
/// **This is the only implementation**, and that is deliberate. An earlier
/// version had `pack` and `pack_deterministic` each assemble the blob, and the
/// unsealed secret-class move was added to one and not the other — so
/// `pack_deterministic` SILENTLY DROPPED secret records. The vector round-trip
/// caught it (S-B recovered 0 records of 1). Two implementations of one rule is
/// the defect shape this whole cycle has been about; there is now one.
pub fn pack_deterministic(
    records: Vec<String>,
    passphrase: Option<&str>,
    iterations: u32,
    salt: [u8; wire::SALT_LEN],
    iv: [u8; wire::IV_LEN],
) -> Result<Vec<u8>, SyswError> {
    pack_deterministic_with(
        records,
        passphrase,
        iterations,
        salt,
        iv,
        Admission::default(),
    )
}

/// [`pack_deterministic`] under a stated [`Admission`]. **Still the only
/// implementation** — the doc comment above is about this function.
pub fn pack_deterministic_with(
    records: Vec<String>,
    passphrase: Option<&str>,
    iterations: u32,
    salt: [u8; wire::SALT_LEN],
    iv: [u8; wire::IV_LEN],
    adm: Admission,
) -> Result<Vec<u8>, SyswError> {
    let (mut payload, mut pub_bytes, mut header) = split(records, adm)?;

    // UNSEALED carries secret classes in the cleartext section — decision 6
    // permits it and F1 flags it at load. Only the sealed path encrypts them.
    if passphrase.is_none() && !payload.secret.is_empty() {
        payload
            .public
            .extend(payload.secret.drain(..).map(|z| (*z).clone()));
        pub_bytes = payload.public.join("\n").into_bytes();
        header.pub_len = pub_bytes.len() as u32;
    }

    let Some(pass) = passphrase else {
        let mut blob = header.encode().to_vec();
        blob.extend_from_slice(&pub_bytes);
        return bound(blob);
    };

    // Checked BEFORE the KDF, not just in `bound`, for two reasons: there is no
    // point running PBKDF2 for a container we are about to refuse, and the
    // operator has already been told to write a generated passphrase down. A
    // refusal that arrives after that ceremony teaches them the note is
    // worthless.
    if !(wire::MIN_ITERATIONS..=wire::MAX_ITERATIONS).contains(&iterations) {
        return Err(SyswError::Iterations(iterations));
    }
    check_passphrase(pass)?;
    // No secret records: nothing to encrypt, so the unsealed container (the
    // CLI's decide_sealing rule), after the passphrase checks above still ran.
    if payload.secret.is_empty() {
        let mut blob = header.encode().to_vec();
        blob.extend_from_slice(&pub_bytes);
        return bound(blob);
    }
    seal_with(payload, pub_bytes, header, pass, iterations, salt, iv)
}

/// Whether the device can be given this passphrase. Every sealing `pack` asks
/// it, and `--passphrase-ask` asks it of the first answer.
pub fn check_passphrase(pass: &str) -> Result<(), SyswError> {
    // NOT a strength rule — those warn and proceed (spec §13 D3), and this must
    // not be mistaken for one. It is an UNOPENABLE-ARTIFACT rule. Rust models
    // "no passphrase" as `None`, so `Some("")` is a real passphrase and this
    // host will happily seal with it and open it again. The device models the
    // absent passphrase as the empty string (`open.go`), so on the machine an
    // empty passphrase reads as "none supplied" and the payload can NEVER be
    // opened — there is no keystroke that expresses it. `--passphrase-ask` plus
    // a bare Enter reaches this, and normalisation collapses whitespace-only to
    // the same place.
    let normalised = crate::seal::passphrase::normalise(pass);
    if normalised.is_empty() {
        return Err(SyswError::EmptyPassphrase);
    }

    // `[passphrase-bounds]` (§12.5), which was DECLARED on both sides and
    // enforced on neither until now — the constant, a const assertion and an
    // arithmetic test were its only references.
    if normalised.len() > wire::PASSPHRASE_MAX {
        return Err(SyswError::PassphraseTooLong(normalised.len()));
    }

    // NARROWED by operator ruling 2026-08-12: every token must be a BIP-39
    // English word. §12.5's character range is 0x20–0x7E, and decision 8
    // deliberately allowed an ASCII passphrase — but the DEVICE offers only a
    // word keyboard, so an ASCII passphrase seals a payload that cannot be typed
    // back in. Given a cheap-and-narrowing choice against building the keyboard,
    // the operator chose to narrow the host.
    //
    // This is deliberately NOT `cliff_above`: that is a word COUNT rule (five or
    // more) and this is only the wordlist half. Two words remain legal and stay
    // below the cliff, which is what decision 8 restored and F2 exists to warn
    // about.
    for (i, tok) in normalised.split_whitespace().enumerate() {
        if bip39::Language::English.find_word(tok).is_none() {
            return Err(SyswError::NotEnterableOnDevice(i + 1));
        }
    }

    // The device's entry has WORDS_MAX slots (`gui/sysw_load.go`), and short
    // words pass the length limit above with more.
    let words = normalised.split_whitespace().count();
    if words > wire::WORDS_MAX {
        return Err(SyswError::PassphraseTooManyWords(words));
    }
    Ok(())
}

/// SPEC §5.3.3 spelling rules for one record that classified; see [`admit_check`].
/// Public for `me`'s argv guard, which lifts `--allow-argv-secret` only for a
/// record `sysw pack` would admit as written (architect-me-bip93-r2-1208 Q1).
pub fn spelling_fault(r: &str, class: record::Class) -> Option<Spelling> {
    if r.contains(['\n', '\r']) {
        return Some(Spelling::LineBreak);
    }
    if r.chars().next().is_some_and(char::is_whitespace)
        || r.chars().next_back().is_some_and(char::is_whitespace)
    {
        return Some(Spelling::Padding);
    }
    match class {
        record::Class::Mnemonic => {
            let canonical = r.split_whitespace().collect::<Vec<_>>().join(" ");
            (r != canonical).then_some(Spelling::MnemonicSeparator)
        }
        record::Class::FreeText | record::Class::Passphrase => match record::decode_text(r) {
            Err(_) => Some(Spelling::NotUtf8Body(
                if r.starts_with(record::PASS_PREFIX) {
                    record::PASS_PREFIX
                } else {
                    record::TEXT_PREFIX
                },
            )),
            // A passphrase is not held to the plate font here: the device
            // refuses one it cannot engrave with a message of its own.
            Ok(text) if class == record::Class::FreeText => text
                .chars()
                .position(|c| !record::plate_has_glyph(c))
                .map(|at| Spelling::NoPlateGlyph(at + 1))
                .or_else(|| {
                    text.chars()
                        .all(|c| matches!(c, ' ' | '\n'))
                        .then_some(Spelling::BlankText)
                }),
            Ok(_) => None,
        },
        _ => None,
    }
}

/// Admission, and **the only place it is decided** (F-246).
///
/// Split out of [`split`] so a caller can run it BEFORE anything expensive or
/// irreversible-looking happens — specifically before `me sysw pack` generates
/// a passphrase and tells the operator to write it down and store it apart from
/// the machine. Refusing after that ceremony hands them material to record
/// off-machine that protects nothing, directly above an error saying the run
/// failed.
///
/// It borrows, so hoisting it costs no clone of records that may be secret.
/// [`split`] calls it first and then partitions, which is why `split`'s loop no
/// longer matches `Unknown` — one rule, one implementation, per this module's
/// own note about `pack`/`pack_deterministic` drifting apart.
pub fn admit_check(records: &[String], adm: Admission) -> Result<(), SyswError> {
    let parents = tx::Parents::of(records);
    for (i, r) in records.iter().enumerate() {
        let class = classify_beside(r, &parents);
        if matches!(class, record::Class::Unknown) {
            return Err(SyswError::Unclassifiable(i, unknown_reason(r, &parents)));
        }
        // SPEC §5.3.3: the spelling that will be WRITTEN, not only its class.
        // Admission only; `classify` keeps its broad reading. First match
        // wins; no refusal names any content of the record.
        if let Some(why) = spelling_fault(r, class) {
            return Err(SyswError::NotCanonical(i, why));
        }
        // H6 §3.2 item 2. A SECOND refusal rule, beside the `Unknown` one and
        // deliberately NOT a `Class::Unknown` / `UnknownReason`: the record is
        // not unclassifiable — it is perfectly well understood and simply not
        // asked for, and a reason enum that said otherwise would make the
        // refusal message lie about what `me` found.
        if !adm.pack_preimage && matches!(class, record::Class::Preimage | record::Class::Phrase) {
            return Err(SyswError::PreimageNotAdmitted(i, class));
        }
        // F-677: `ms hashlock`'s F-539 stop, on the one other surface that
        // hashes a phrase. The SAME predicate, called on the phrase as the
        // record carries it (everything after the first comma, no trim, no
        // case fold), so the two tools cannot disagree about which phrase
        // stops. Admission, not classification: the record is still a
        // `Phrase`, and `--expect`/sealing see it as one.
        if matches!(class, record::Class::Phrase) && !adm.phrase_looks_like_digest_ok {
            if let Some(Ok(composer_records::ComposerRecord::Phrase(p))) =
                composer_records::parse(r)
            {
                if let Some(chars) = ms_codec::hashlock::looks_like_digest(p.phrase.as_bytes()) {
                    return Err(SyswError::PhraseLooksLikeDigest(i, chars));
                }
            }
        }
    }
    // S1 §14c: after every record is placed, the mr1 chunk-set rule over the
    // payload. Only the strings that passed §14b reach it.
    if records.iter().any(|r| mr::is_candidate(r)) {
        mr::check_sets(records).map_err(SyswError::MrSet)?;
    }
    if let Some(i) = parent_not_needed(records, &parents) {
        return Err(SyswError::ParentNotNeeded(i));
    }
    Ok(())
}

/// The transactions of the `tx:` records and of the `mt1` sets that are whole.
fn payments(records: &[String]) -> Vec<tx::TxSummary> {
    let tx = records.iter().filter(|r| r.starts_with(record::TX_PREFIX));
    let mut all: Vec<_> = tx
        .filter_map(|r| tx::parse(&record::decode_body(r).ok()?).ok())
        .collect();
    for (_, members, _) in mt::set_problems(records) {
        let set: Vec<String> = members.iter().map(|&i| records[i].clone()).collect();
        let read = mt_codec::pipeline::decode(&set).ok();
        all.extend(read.and_then(|d| tx::parse(&d.bytes).ok()));
    }
    all
}

/// The first `parent:` record that proves no empty input of a payment beside it: the
/// wrong one was given, or one too many.
fn parent_not_needed(records: &[String], parents: &tx::Parents) -> Option<usize> {
    let mut used = vec![];
    for mut t in payments(records) {
        used.extend(parents.settle(&mut t));
    }
    let is_parent = |i: &usize| records[*i].starts_with(record::PARENT_PREFIX);
    (0..records.len())
        .filter(is_parent)
        .find(|i| !used.contains(i))
}

/// Where there is a `parent:` record: the empty inputs of the payments beside it that
/// none of those proves. Each with the output that it spends, and whether an empty input
/// before it spends that output too.
pub fn inputs_without_a_parent(records: &[String]) -> Vec<(usize, String, u32, bool)> {
    let is_parent = |r: &String| r.starts_with(record::PARENT_PREFIX);
    if !records.iter().any(is_parent) {
        return vec![];
    }
    let parents = tx::Parents::of(records);
    let mut wanted = vec![];
    for mut t in payments(records) {
        parents.settle(&mut t);
        let mut seen = std::collections::BTreeSet::new();
        for (input, txid, vout) in &t.empty_inputs {
            let again = !seen.insert((txid, vout));
            if t.unsigned_inputs.contains(input) {
                wanted.push((*input, txid.clone(), *vout, again));
            }
        }
    }
    wanted
}

fn split(
    records: Vec<String>,
    adm: Admission,
) -> Result<(Payload, Vec<u8>, wire::Header), SyswError> {
    // Wrapped so a refusal below drops a secret record wiped, not freed as
    // is; the loop moves each record out into its own wrapper.
    let mut records = Zeroizing::new(records);
    // Admission first, so the partition below is total: every record is either
    // secret or public by the time it runs.
    admit_check(&records, adm)?;
    // §6a: at most ONE `now:` record. The SECOND valid one is named; a
    // malformed one was already refused above as Unknown.
    let nows = composer_records::now_indices(&records);
    if nows.len() > 1 {
        return Err(SyswError::SecondNow(nows[1]));
    }
    let mut payload = Payload::default();
    for r in std::mem::take(&mut *records) {
        // SPEC_hashlock_kinds §6: "Input is liberal, output is conservative."
        // THE PRODUCER RULE HAPPENS HERE, not in `hash_record` alone -- an
        // explicit `hash:sha256:<64hex>` is ACCEPTED on input and must never
        // reach the wire, because the SHIPPED device's parser demands a
        // 64-character body and would treat the tagged form as ClassUnknown
        // and inert. Storing the operator's text verbatim published a record
        // every existing device silently ignores (R0 round 1, I-1).
        //
        // Only `hash:` records are touched; every other class is byte-identical
        // to what the operator wrote, which is what keeps `now:` timestamps and
        // `key:` text exactly as they were.
        let r = match composer_records::parse(&r) {
            Some(Ok(composer_records::ComposerRecord::Hash(lock))) => {
                composer_records::hash_record(&lock)
            }
            _ => r,
        };
        if classify(&r).is_secret() {
            payload.secret.push(Zeroizing::new(r));
        } else {
            payload.public.push(r);
        }
    }
    let pub_bytes = payload.public.join("\n").into_bytes();
    let header = wire::Header {
        pub_len: pub_bytes.len() as u32,
        ..Default::default()
    };
    Ok((payload, pub_bytes, header))
}

fn seal_with(
    payload: Payload,
    pub_bytes: Vec<u8>,
    mut header: wire::Header,
    pass: &str,
    iterations: u32,
    salt: [u8; wire::SALT_LEN],
    iv: [u8; wire::IV_LEN],
) -> Result<Vec<u8>, SyswError> {
    let secret: Vec<&str> = payload.secret.iter().map(|s| s.as_str()).collect();
    let plaintext = Zeroizing::new(secret.join("\n").into_bytes());
    header.iterations = iterations;
    header.salt = salt;
    header.iv = iv;
    header.ct_len = plaintext.len() as u32;

    // AAD is taken from the ASSEMBLED bytes, never re-encoded, so what is bound
    // is exactly what a reader will parse.
    let mut blob = header.encode().to_vec();
    blob.extend_from_slice(&pub_bytes);
    let aad = blob.clone();
    let normalised = crate::seal::passphrase::normalise(pass);
    let key = crate::seal::crypto::derive_key(&normalised, &salt, iterations);
    let sealed = crate::seal::crypto::seal_bytes(&key, &iv, &aad, &plaintext)
        .map_err(|_| SyswError::Crypto)?;
    blob.extend_from_slice(&sealed);
    bound(blob)
}

/// The last gate every emitted container passes — both the sealed and unsealed
/// paths end here.
///
/// **The writer must refuse everything the reader refuses.** The pre-flash
/// review found it did not: `--iterations 5` and an over-long section both
/// produced a container that `Header::parse` rejects, at exit 0, and
/// `--region` would then have written that to flash. For a SEALED payload that
/// is a seed backup nobody can ever open.
///
/// The fix is deliberately not a second copy of the reader's bounds — two
/// copies of one rule is exactly how these drifted apart, and it is the defect
/// shape this whole module has been fighting. Instead: **run the reader.** Any
/// future divergence fails here rather than on steel.
fn bound(blob: Vec<u8>) -> Result<Vec<u8>, SyswError> {
    if blob.len() > wire::REGION_LEN {
        return Err(SyswError::TooLarge(blob.len()));
    }
    wire::Header::parse(&blob).map_err(SyswError::Wire)?;
    Ok(blob)
}

/// A packed container padded out to a full [`wire::REGION_LEN`] image, ready to
/// write at [`wire::REGION_ADDR`] (`me sysw pack --region`; F-700, so the
/// Refugium app pads through the same code as the CLI).
///
/// The tail is `0xFF`, the ERASED state of NOR flash, so the image is
/// byte-for-byte what the region reads back with only the container written.
/// Padding moves neither the identity nor the digest: both bound themselves by
/// the header's declared total.
///
/// Refuses what [`bound`] refuses (a blob larger than the region, and one
/// `Header::parse` would not parse) and also one shorter than its header
/// declares (the `TooShort` `open` returns). A caller holding something that is
/// not a container gets an error here, not a region image of it.
pub fn region_image(blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, SyswError> {
    if blob.len() > wire::REGION_LEN {
        return Err(SyswError::TooLarge(blob.len()));
    }
    let h = wire::Header::parse(blob).map_err(SyswError::Wire)?;
    if blob.len() < h.total_len() {
        return Err(SyswError::Wire(wire::WireError::TooShort(blob.len())));
    }
    let mut img = Zeroizing::new(vec![0xFFu8; wire::REGION_LEN]);
    img[..blob.len()].copy_from_slice(blob);
    Ok(img)
}

/// Parse and, if sealed, decrypt.
pub fn open(blob: &[u8], passphrase: Option<&str>) -> Result<Payload, SyswError> {
    let h = wire::Header::parse(blob).map_err(SyswError::Wire)?;
    if blob.len() < h.total_len() {
        return Err(SyswError::Wire(wire::WireError::TooShort(blob.len())));
    }
    let pub_end = wire::HEADER_LEN + h.pub_len as usize;
    let public_bytes = &blob[wire::HEADER_LEN..pub_end];
    let public = split_records(public_bytes)?;

    if !h.sealed() {
        return Ok(Payload {
            public,
            secret: Vec::new(),
        });
    }
    let Some(pass) = passphrase else {
        return Err(SyswError::PassphraseMismatch);
    };
    let aad = &blob[..pub_end];
    let ct = &blob[pub_end..h.total_len()];
    let normalised = crate::seal::passphrase::normalise(pass);
    let key = crate::seal::crypto::derive_key(&normalised, &h.salt, h.iterations);
    let pt =
        crate::seal::crypto::open_bytes(&key, &h.iv, aad, ct).map_err(|_| SyswError::OpenFailed)?;
    let secret = split_records(&pt)?
        .into_iter()
        .map(Zeroizing::new)
        .collect();
    Ok(Payload { public, secret })
}

fn split_records(b: &[u8]) -> Result<Vec<String>, SyswError> {
    let s = std::str::from_utf8(b).map_err(|_| SyswError::NotUtf8)?;
    if s.is_empty() {
        return Ok(Vec::new());
    }
    Ok(s.split('\n').map(str::to_owned).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The variant's name, nested reasons included. No wildcard: a new
    /// variant does not compile until it is named here, and the table test
    /// then fails until the table holds it.
    fn sysw_variant(e: &SyswError) -> &'static str {
        match e {
            SyswError::Wire(w) => match w {
                wire::WireError::TooShort(_) => "Wire::TooShort",
                wire::WireError::BadMagic => "Wire::BadMagic",
                wire::WireError::UnknownVersion(_) => "Wire::UnknownVersion",
                wire::WireError::UnknownKdf(_) => "Wire::UnknownKdf",
                wire::WireError::UnknownAead(_) => "Wire::UnknownAead",
                wire::WireError::ReservedBits => "Wire::ReservedBits",
                wire::WireError::UnsealedField(_) => "Wire::UnsealedField",
                wire::WireError::SectionTooLong => "Wire::SectionTooLong",
                wire::WireError::Iterations(_) => "Wire::Iterations",
            },
            SyswError::Unclassifiable(_, r) => match r {
                UnknownReason::NonHexBody(_) => "Unclassifiable::NonHexBody",
                UnknownReason::NotATransaction(_) => "Unclassifiable::NotATransaction",
                UnknownReason::NotAParent(_) => "Unclassifiable::NotAParent",
                UnknownReason::UnsignedInputs(_) => "Unclassifiable::UnsignedInputs",
                UnknownReason::Bip93OutsideTheProfile(_) => {
                    "Unclassifiable::Bip93OutsideTheProfile"
                }
                UnknownReason::PreimagePlate { .. } => "Unclassifiable::PreimagePlate",
                UnknownReason::TagKindMismatch => "Unclassifiable::TagKindMismatch",
                UnknownReason::Ms1Unread(_) => "Unclassifiable::Ms1Unread",
                UnknownReason::OtherLanguage(_) => "Unclassifiable::OtherLanguage",
                UnknownReason::WrongChecksum(_) => "Unclassifiable::WrongChecksum",
                UnknownReason::Unrecognised => "Unclassifiable::Unrecognised",
                UnknownReason::Composer(_) => "Unclassifiable::Composer",
                UnknownReason::Mr(_) => "Unclassifiable::Mr",
            },
            SyswError::Iterations(_) => "Iterations",
            SyswError::TooLarge(_) => "TooLarge",
            SyswError::SecondNow(_) => "SecondNow",
            SyswError::ParentNotNeeded(_) => "ParentNotNeeded",
            SyswError::Crypto => "Crypto",
            SyswError::PassphraseMismatch => "PassphraseMismatch",
            SyswError::OpenFailed => "OpenFailed",
            SyswError::EmptyPassphrase => "EmptyPassphrase",
            SyswError::NotEnterableOnDevice(_) => "NotEnterableOnDevice",
            SyswError::PassphraseTooLong(_) => "PassphraseTooLong",
            SyswError::PassphraseTooManyWords(_) => "PassphraseTooManyWords",
            SyswError::NotUtf8 => "NotUtf8",
            SyswError::MrSet(_) => "MrSet",
            SyswError::PreimageNotAdmitted(..) => "PreimageNotAdmitted",
            SyswError::PhraseLooksLikeDigest(..) => "PhraseLooksLikeDigest",
            SyswError::NotCanonical(..) => "NotCanonical",
        }
    }

    /// R13's table test: EVERY SyswError variant (nested reasons included),
    /// each with its expected code written as a literal.
    #[test]
    fn every_sysw_error_maps_to_its_exit_code() {
        use wire::WireError as W;
        use UnknownReason as U;
        let un = |r| SyswError::Unclassifiable(0, r);
        let table: Vec<(SyswError, u8)> = vec![
            (SyswError::Wire(W::TooShort(1)), 2),
            (SyswError::Wire(W::BadMagic), 2),
            (SyswError::Wire(W::UnknownVersion(9)), 2),
            (SyswError::Wire(W::UnknownKdf(9)), 2),
            (SyswError::Wire(W::UnknownAead(9)), 2),
            (SyswError::Wire(W::ReservedBits), 2),
            (SyswError::Wire(W::SectionTooLong), 2),
            (SyswError::Wire(W::Iterations(1)), 2),
            (SyswError::Iterations(1), 64),
            (un(U::NonHexBody("x")), 2),
            (un(U::NotATransaction(tx::TxError::Truncated)), 2),
            (un(U::NotAParent(tx::ParentError::HoldsWitnesses)), 2),
            (un(U::UnsignedInputs(vec![0])), 2),
            (un(U::Bip93OutsideTheProfile(0)), 2),
            (
                un(U::PreimagePlate {
                    id: PreimageId::HashOtherCase,
                    x_len: None,
                }),
                2,
            ),
            (un(U::TagKindMismatch), 2),
            (un(U::Ms1Unread("x".into())), 2),
            (un(U::OtherLanguage("french")), 2),
            (un(U::WrongChecksum(12)), 2),
            (un(U::Unrecognised), 2),
            (
                un(U::Composer(
                    composer_records::ComposerRecordError::KeyNetwork,
                )),
                2,
            ),
            (
                un(U::Mr(MrFailure {
                    reason: mr::MrReason::Case,
                    len: 1,
                    prefix: "mr1x".into(),
                })),
                2,
            ),
            (SyswError::TooLarge(1), 2),
            (SyswError::SecondNow(1), 2),
            (SyswError::ParentNotNeeded(1), 2),
            (SyswError::Crypto, 101),
            (SyswError::PassphraseMismatch, 2),
            (SyswError::OpenFailed, 1),
            (SyswError::EmptyPassphrase, 2),
            (SyswError::NotEnterableOnDevice(1), 2),
            (SyswError::PassphraseTooLong(1), 2),
            (SyswError::PassphraseTooManyWords(25), 2),
            (SyswError::NotUtf8, 2),
            (
                SyswError::MrSet(mr::Refusal {
                    reason: mr::Reason::SetCount,
                    detail: mr::Detail::Record(0),
                }),
                2,
            ),
            (
                SyswError::PreimageNotAdmitted(0, record::Class::Codex32Secret),
                8,
            ),
            (SyswError::PhraseLooksLikeDigest(0, 64), 8),
            (SyswError::NotCanonical(0, Spelling::Padding), 2),
        ];
        let names: std::collections::BTreeSet<_> =
            table.iter().map(|(e, _)| sysw_variant(e)).collect();
        assert_eq!(names.len(), table.len(), "a variant is listed twice");
        assert_eq!(names.len(), 37, "the table must list every variant");
        for (e, want) in table {
            assert_eq!(e.exit_code(), want, "{e:?}");
        }
    }

    const PASS: &str = "abandon abandon abandon abandon abandon abandon";
    const ITER: u32 = wire::MIN_ITERATIONS;

    fn md1() -> String {
        "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk".into()
    }

    #[test]
    fn unsealed_round_trips_and_has_no_ciphertext() {
        let recs = vec![record::encode_text("Hello, World!"), md1()];
        let blob = pack(recs.clone(), None, ITER).unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        assert!(!h.sealed(), "no passphrase means no ciphertext");
        assert_eq!(h.ct_len, 0);
        let p = open(&blob, None).unwrap();
        assert_eq!(p.public, recs);
        assert!(p.secret.is_empty());
    }

    #[test]
    fn sealed_round_trips_with_the_secret_encrypted() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let recs = vec![md1(), secret.to_string()];
        let blob = pack(recs, Some(PASS), ITER).unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        assert!(h.sealed());
        assert!(h.pub_len > 0, "the md1 stays public");
        assert!(
            !blob.windows(secret.len()).any(|w| w == secret.as_bytes()),
            "the secret must not appear in the blob in the clear"
        );
        let p = open(&blob, Some(PASS)).unwrap();
        assert_eq!(p.public, vec![md1()]);
        assert_eq!(p.secret.len(), 1);
        assert_eq!(&**p.secret[0], secret);
    }

    /// The case that cost this cycle three R0 findings: pub_len == 0, so there
    /// is no digest to show and opening is what authenticates it.
    #[test]
    fn a_secrets_only_sealed_payload_has_no_public_section_and_still_opens() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let blob = pack(vec![secret.to_string()], Some(PASS), ITER).unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        assert_eq!(h.pub_len, 0, "nothing public");
        assert!(h.sealed());
        let p = open(&blob, Some(PASS)).unwrap();
        assert_eq!(&**p.secret[0], secret);
    }

    #[test]
    fn a_wrong_passphrase_fails_and_a_missing_one_is_named() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let blob = pack(vec![secret.to_string()], Some(PASS), ITER).unwrap();
        assert_eq!(
            open(&blob, Some("wrong words here friend now")).unwrap_err(),
            SyswError::OpenFailed
        );
        assert_eq!(
            open(&blob, None).unwrap_err(),
            SyswError::PassphraseMismatch
        );
    }

    /// **The AAD binding, exhaustively.** Every byte of `header ‖ public
    /// section` must be covered, or an attacker swaps a public record for one
    /// encoding THEIR xpub and the tag still verifies.
    ///
    /// Run at the crypto layer rather than through `open`, deliberately: `open`
    /// derives a key per call, so a byte-by-byte sweep would pay a 100,000-round
    /// KDF for each of ~90 positions. Here the key is derived ONCE and every
    /// position is checked. `open_wires_the_same_aad_in` below is what ties this
    /// to the real entry point.
    #[test]
    fn every_byte_of_the_aad_is_bound() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let blob = pack(vec![md1(), secret.to_string()], Some(PASS), ITER).unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        let pub_end = wire::HEADER_LEN + h.pub_len as usize;
        let key = crate::seal::crypto::derive_key(
            &crate::seal::passphrase::normalise(PASS),
            &h.salt,
            h.iterations,
        );
        let ct = &blob[pub_end..h.total_len()];

        assert!(
            crate::seal::crypto::open_bytes(&key, &h.iv, &blob[..pub_end], ct).is_ok(),
            "the unmutated AAD must open"
        );
        for i in 0..pub_end {
            let mut aad = blob[..pub_end].to_vec();
            aad[i] ^= 0x01;
            assert!(
                crate::seal::crypto::open_bytes(&key, &h.iv, &aad, ct).is_err(),
                "byte {i} of header-plus-public-section is not bound into the AAD"
            );
        }
    }

    /// Ties the exhaustive crypto-layer check above to the real entry point:
    /// altering a public record must make `open` fail, and the alteration is to
    /// another VALID record so the payload is not merely refused structurally
    /// before the AEAD ever runs.
    #[test]
    fn open_wires_the_same_aad_in() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let a = record::encode_text("aaaa");
        let b = record::encode_text("bbbb");
        assert_eq!(a.len(), b.len(), "same length, so only the CONTENT differs");
        let blob = pack(vec![a.clone(), secret.to_string()], Some(PASS), ITER).unwrap();
        let at = blob
            .windows(a.len())
            .position(|w| w == a.as_bytes())
            .unwrap();
        let mut tampered = blob.clone();
        tampered[at..at + b.len()].copy_from_slice(b.as_bytes());
        assert_eq!(
            open(&tampered, Some(PASS)).unwrap_err(),
            SyswError::OpenFailed,
            "a valid-for-valid public swap must fail the tag"
        );
    }

    /// `bound`'s SIZE edge. Added because cargo-mutants showed `>` was
    /// indistinguishable from `>=` and `==`: nothing exercised a blob at exactly
    /// the region size.
    ///
    /// The fixture was `vec![0u8; N]` until `bound` also began parsing its own
    /// output (pre-flash review C1). All-zeros has no MAGIC, so it now fails for
    /// the wrong reason and would no longer pin the boundary. A REAL container
    /// padded to length keeps the original mutant dead: `Header::parse` reads
    /// only the header, so trailing bytes are legal, and the size check still
    /// runs first.
    #[test]
    fn a_blob_exactly_filling_the_region_is_legal_and_one_byte_more_is_not() {
        let real = pack(vec!["text:6869".into()], None, wire::MIN_ITERATIONS).unwrap();
        let pad_to = |n: usize| {
            let mut v = real.clone();
            v.resize(n, 0xFF);
            v
        };
        assert!(
            bound(pad_to(wire::REGION_LEN)).is_ok(),
            "exactly REGION_LEN fits"
        );
        assert_eq!(
            bound(pad_to(wire::REGION_LEN + 1)).unwrap_err(),
            SyswError::TooLarge(wire::REGION_LEN + 1)
        );
    }

    /// F-700: `region_image` is the library form of `--region`. The image is
    /// the container then `0xFF` to exactly the region, and it refuses what
    /// `bound` refuses.
    #[test]
    fn region_image_pads_with_erased_flash_and_refuses_what_bound_refuses() {
        let real = pack(vec!["text:6869".into()], None, wire::MIN_ITERATIONS).unwrap();
        let img = region_image(&real).unwrap();
        assert_eq!(img.len(), wire::REGION_LEN);
        assert_eq!(&img[..real.len()], &real[..]);
        assert!(img[real.len()..].iter().all(|&b| b == 0xFF));

        let mut full = real.clone();
        full.resize(wire::REGION_LEN, 0xFF);
        assert_eq!(&region_image(&full).unwrap()[..], &full[..]);

        full.push(0xFF);
        assert_eq!(
            region_image(&full).unwrap_err(),
            SyswError::TooLarge(wire::REGION_LEN + 1)
        );
        assert!(matches!(
            region_image(&[0u8; 64]).unwrap_err(),
            SyswError::Wire(_)
        ));
    }

    /// R1 (FIX_me_inspection_fail_open, bh-me-I7): a container missing its
    /// last public byte is refused with the error `open` returns.
    #[test]
    fn region_image_refuses_a_blob_missing_its_last_public_byte() {
        let blob = pack(vec!["text:6869".into()], None, wire::MIN_ITERATIONS).unwrap();
        assert_eq!(blob.len(), 61);
        assert_eq!(
            region_image(&blob[..60]).unwrap_err(),
            SyswError::Wire(wire::WireError::TooShort(60))
        );
    }

    /// R2 (FIX_me_inspection_fail_open, bh-me-I7): a sealed container missing
    /// its last tag byte is refused likewise.
    #[test]
    fn region_image_refuses_a_sealed_blob_missing_its_last_tag_byte() {
        let blob = pack(
            vec!["text:6162".into(), "pass:6869".into()],
            Some(PASS),
            wire::MIN_ITERATIONS,
        )
        .unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        assert!(h.sealed());
        assert_eq!(h.total_len(), blob.len());
        assert_eq!(
            region_image(&blob[..blob.len() - 1]).unwrap_err(),
            SyswError::Wire(wire::WireError::TooShort(blob.len() - 1))
        );
    }

    /// C1, as a property rather than two cases: whatever `pack` emits, the
    /// reader accepts. This is the invariant `bound` now enforces by running the
    /// reader, and it is what makes a writer/reader drift impossible to ship.
    #[test]
    fn pack_never_emits_what_the_reader_would_refuse() {
        for iters in [0, 1, 5, wire::MIN_ITERATIONS - 1, wire::MAX_ITERATIONS + 1] {
            assert!(
                pack(vec!["text:6869".into()], Some(PASS), iters).is_err(),
                "sealed pack accepted out-of-range iterations {iters}"
            );
        }
        // SIZED FROM THE CAP, never hard-coded. This used to build a literal
        // 30 records, which was comfortably past 8191 and stopped testing
        // anything the moment the cap was raised to 32,734: the section it
        // produced became legal, and `pack` was right to accept it. A count
        // derived from the constant cannot go quietly vacuous that way.
        const REC_LEN: usize = "text:".len() + 800; // 400 hex pairs
        let n = wire::MAX_SECTION_LEN / (REC_LEN + 1) + 2; // + the LF between records
        let section_len = n * REC_LEN + (n - 1);
        assert!(
            section_len > wire::MAX_SECTION_LEN,
            "the fixture must exceed the cap to test anything: {section_len} vs {}",
            wire::MAX_SECTION_LEN
        );
        let huge: Vec<String> = (0..n)
            .map(|_| format!("text:{}", "61".repeat(400)))
            .collect();
        assert!(
            pack(huge, None, wire::MIN_ITERATIONS).is_err(),
            "pack accepted a section its own parser rejects"
        );
    }

    /// `open`'s truncation check. The `<` -> `>` mutant survived because nothing
    /// handed `open` a blob shorter than its header declares.
    #[test]
    fn open_refuses_a_blob_shorter_than_its_header_declares() {
        let blob = pack(vec![md1()], None, ITER).unwrap();
        let short = &blob[..blob.len() - 1];
        assert_eq!(
            open(short, None).unwrap_err(),
            SyswError::Wire(wire::WireError::TooShort(short.len()))
        );
        assert!(
            open(&blob, None).is_ok(),
            "the untruncated blob still opens"
        );
    }

    #[test]
    fn an_unclassifiable_record_is_refused_with_its_index() {
        assert_eq!(
            pack(vec![md1(), "not a record".into()], None, ITER),
            Err(SyswError::Unclassifiable(1, UnknownReason::Unrecognised))
        );
    }

    /// The two `Unknown` cases must not collapse to one message. A reserved
    /// prefix with a plain-text body is the mistake everyone makes first, and
    /// its remedy — hex-encode the body — has nothing to do with the
    /// descriptor/address gap the other case is about.
    #[test]
    fn a_reserved_prefix_with_a_plain_body_reports_the_body_not_the_gap() {
        for (prefix, record) in [
            (record::PASS_PREFIX, "pass:correct horse battery staple"),
            (record::TEXT_PREFIX, "text:SEEDHAMMER II DEMO PAYLOAD"),
        ] {
            assert_eq!(
                pack(vec![record.into()], None, ITER),
                Err(SyswError::Unclassifiable(
                    0,
                    UnknownReason::NonHexBody(prefix)
                )),
                "{record}"
            );
        }
    }

    /// **A valid BIP-93 codex32 is refused for the PROFILE, not by the
    /// classifier — and the refusal has to say which.** `Unrecognised`'s message
    /// reads "not an md1/mk1/ms1/mt1 string", which is false here: these ARE
    /// `ms1` strings. Constellation `ms1` is a two-gate profile over BIP-93, so
    /// BIP-93's own vectors land outside it while being perfectly good codex32.
    ///
    /// The 90-character row carries the id `entr` and still fails, so a
    /// diagnosis that blamed only the tag would be wrong about it.
    #[test]
    fn a_valid_bip93_codex32_names_the_profile_not_the_classifier() {
        // BIP-93 test vectors 1, 4 and 3 (fork: codex32/codex32_test.go), then
        // MS1_90 — `entr`, but 90 characters.
        for (s, len) in [
            ("ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw", 48usize),
            (
                "ms10leetsllhdmn9m42vcsamx24zrxgs3qrl7ahwvhw4fnzrhve25gvezzyqqtum9pgv99ycma",
                74,
            ),
            ("ms13cashsllhdmn9m42vcsamx24zrxgs3qqjzqud4m0d6nln", 48),
            (
                "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqutd7mdh2lc8h2",
                90,
            ),
        ] {
            assert_eq!(s.chars().count(), len, "vector is not {len} characters");
            assert_eq!(
                pack(vec![s.into()], None, ITER),
                Err(SyswError::Unclassifiable(
                    0,
                    UnknownReason::Bip93OutsideTheProfile(len)
                )),
                "{s}"
            );
        }
    }

    /// H0 (SPEC_ms_hashlock §9): a preimage plate is refused for its KIND,
    /// named as such, and NOT as "outside the profile" — it is 75 characters,
    /// inside the profile, and the profile arm would claim it if it ran first.
    /// MUTATION (measured at ms-codec 0.7): swap the two arms in `unknown_reason`
    /// -> `Bip93OutsideTheProfile(75)`. At 0.8 the plate DECODES, so
    /// `bip93_outside_the_profile` is false for it and the swap yields
    /// `Unrecognised` instead; the test still fails either way.
    #[test]
    fn a_preimage_plate_is_named_not_misdiagnosed() {
        const PLATE: &str =
            "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";
        assert_eq!(PLATE.chars().count(), 75);
        // H6 §3.2: a WELL-FORMED plate (id `hash`) is now a CLASS, so without
        // --pack-preimage it is refused by the admission rule and not by the
        // "unclassifiable" one. The distinction is the finding H6 folded: the
        // record is not unclassifiable -- it is perfectly well understood and
        // simply not asked for -- and the refusal says so and names the flag.
        assert_eq!(
            pack(vec![PLATE.into()], None, ITER),
            Err(SyswError::PreimageNotAdmitted(0, record::Class::Preimage)),
        );
        // ... and WITH the flag it is admitted.
        assert!(pack_with(
            vec![PLATE.into()],
            None,
            ITER,
            Admission {
                pack_preimage: true,
                ..Default::default()
            }
        )
        .is_ok());
        // R0 r0 fidelity I-1: the DIAGNOSTIC shape names a 0x03 single whatever
        // its id, exactly as the device's IsPreimage does -- the seam corpus's
        // `test`-id 33-byte row is a plate here; its 48-char sibling (a 16-byte
        // payload) is not.
        //
        // H6 §4.3 narrows only ADMISSION: `preimage_plate` is unchanged and is
        // still what names this record in the refusal, so a mistagged plate is
        // called a preimage plate rather than "unrecognised" -- and
        // --pack-preimage does NOT admit it, which the row below asserts.
        assert_eq!(
            pack(
                vec![
                    "ms10testsqvrsu9guyv4rzwplgex4gkmzd9c8wl593jfe4gdg47mtm3xt6tv7qh3pm4xrfdlvvp"
                        .into()
                ],
                None,
                ITER
            ),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate {
                    id: PreimageId::Other,
                    x_len: None
                }
            )),
        );
        assert!(!matches!(
            pack(
                vec!["ms10testsqv0qqqqqqqqqqqqqqqqqqqqqqq8mzk8tjfdnjn5".into()],
                None,
                ITER
            ),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate { .. }
            ))
        ));
        // R0 r0 tests I-3: a kind-0x03 single whose X is not 32 bytes (id hash,
        // 16-byte X, 50 characters) is refused by the codec as
        // PreimageLengthMismatch and is named a preimage plate here too.
        assert_eq!(
            pack(
                vec!["ms10hashsqw46h2at4w46h2at4w46h2at4w4ssrnvvaudn2k4d".into()],
                None,
                ITER
            ),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate {
                    id: PreimageId::Hash,
                    x_len: Some(16)
                }
            )),
        );
        // H6 §4.3, the funds-relevant row: --pack-preimage admits the id `hash`
        // and NOTHING else. A kind-0x03 single under any other id stays
        // unclassifiable WITH the flag, so a plain BIP-93 33-byte secret
        // beginning 0x03 -- roughly 1 in 256 of them -- never reaches a flow
        // that engraves.
        //
        // MUTATION: drop the id test from `preimage_plate_admissible` -> this
        // becomes Ok(_) and the mistagged record is packed.
        assert_eq!(
            pack_with(
                vec![
                    "ms10testsqvrsu9guyv4rzwplgex4gkmzd9c8wl593jfe4gdg47mtm3xt6tv7qh3pm4xrfdlvvp"
                        .into()
                ],
                None,
                ITER,
                Admission {
                    pack_preimage: true,
                    ..Default::default()
                }
            ),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate {
                    id: PreimageId::Other,
                    x_len: None
                }
            )),
        );
        // Post-impl M-3: the `unshared` conjunct and the case-insensitive share
        // index are load-bearing. A 2-of-N SHARE whose SSS point begins 0x03
        // (seam corpus `bip93-share-payload-0x03`) is NOT a plate --
        // MUTATION: drop `unshared` -> PreimagePlate. The UPPERCASE plate (the
        // QR-alphanumeric form) IS one -- MUTATION: make the share-index test
        // case-sensitive -> Unrecognised.
        assert!(!matches!(
            pack(
                vec![
                    "ms12testaqv0qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqdq7pl8qdc5tsp"
                        .into()
                ],
                None,
                ITER
            ),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate { .. }
            ))
        ));
        assert_eq!(
            pack(vec![PLATE.to_ascii_uppercase()], None, ITER),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::PreimagePlate {
                    id: PreimageId::HashOtherCase,
                    x_len: None
                }
            )),
        );
        // The control: an entr string of the same length is still a seed.
        assert!(matches!(
            classify("ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqcwugpdxtfme2w"),
            record::Class::Codex32Secret
        ));
    }

    /// H1b: an id/kind MISMATCH (SPEC_ms_hashlock §1 rule 2, ruling L24) is named
    /// as such, not as "outside the profile". The string is the seam corpus's
    /// `preimage-shape-entr-id` row: kind byte 0x03 under the id `entr`.
    /// MUTATION: remove the TagKindMismatch arm -> `Bip93OutsideTheProfile(75)`.
    #[test]
    fn an_id_kind_mismatch_is_named_not_misdiagnosed() {
        const MISMATCH: &str =
            "ms10entrsqv0qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq5gz69g08wwtz9";
        assert_eq!(MISMATCH.chars().count(), 75);
        assert_eq!(
            pack(vec![MISMATCH.into()], None, ITER),
            Err(SyswError::Unclassifiable(0, UnknownReason::TagKindMismatch)),
        );
    }

    /// **THE CONTROL, in both directions.** Without it, a predicate that
    /// answered `true` for everything would pass the test above.
    ///
    /// Left: things that are not BIP-93 at all must stay `Unrecognised` — a
    /// string with `ms1`'s letters and a bad checksum is not "outside the
    /// profile", it is not codex32. Right: a real constellation `ms1` must still
    /// PACK, which is what proves the diagnostic changed and the admission set
    /// did not.
    #[test]
    fn the_profile_arm_is_gated_on_a_real_bip93_parse() {
        for s in [
            // BIP-93's own bad-checksum vector, and `ms1` + filler.
            "ms10fauxsxxxxxxxxxxxxxxxxxxxxxxxxxxve740yyge2ghp",
            "ms1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
            "this is not a record of any class",
        ] {
            assert_eq!(
                pack(vec![s.into()], None, ITER),
                Err(SyswError::Unclassifiable(0, UnknownReason::Unrecognised)),
                "{s}"
            );
        }
        for s in [
            "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f",
            "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw",
        ] {
            assert_eq!(classify(s), record::Class::Codex32Secret, "{s}");
            assert!(
                pack(vec![s.into()], None, ITER).is_ok(),
                "{s} must still pack"
            );
        }
    }

    /// Uppercase hex is not lowercase hex, and §5.3.1 means the lowercase one:
    /// EPD §6.6 hashes the section lowercased, so accepting uppercase would let
    /// two spellings of one record produce two digests.
    #[test]
    fn an_uppercase_hex_body_is_still_a_non_hex_body() {
        assert_eq!(
            pack(vec!["text:5345454448414D4D4552".into()], None, ITER),
            Err(SyswError::Unclassifiable(
                0,
                UnknownReason::NonHexBody(record::TEXT_PREFIX)
            ))
        );
    }

    #[test]
    fn the_sealed_payload_magic_is_refused_here() {
        let mut blob = pack(vec![md1()], None, ITER).unwrap();
        blob[..8].copy_from_slice(b"MNEMBLOB");
        assert_eq!(
            open(&blob, None).unwrap_err(),
            SyswError::Wire(wire::WireError::BadMagic)
        );
    }

    /// A secret with NO passphrase goes in the cleartext section, and that is
    /// correct: spec decision 6 permits the plaintext variant to carry secret
    /// classes, flagged by F1 at load rather than refused at creation.
    ///
    /// The first version of this test asserted a REFUSAL and failed. My test was
    /// wrong, not the code — and wrong in a specific direction worth recording:
    /// it re-imposed exactly the blocking security machinery §13 demoted. Test
    /// expectations drift back toward the stricter rule unless the demotion is
    /// asserted, so this asserts it.
    #[test]
    fn a_secret_without_a_passphrase_is_carried_in_the_clear_not_refused() {
        let secret = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let blob = pack(vec![secret.to_string()], None, ITER).unwrap();
        let h = wire::Header::parse(&blob).unwrap();
        assert!(!h.sealed());
        assert!(h.pub_len > 0, "it is carried, in the public section");
        let p = open(&blob, None).unwrap();
        assert_eq!(p.public, vec![secret.to_string()]);
        assert_eq!(
            classify(&p.public[0]),
            record::Class::Mnemonic,
            "still classifies as secret, so F1 has something to flag"
        );
    }

    #[test]
    fn five_wordlist_tokens_are_above_even_when_degenerate() {
        // The documented consequence, asserted so nobody "fixes" it later.
        assert!(cliff_above("abandon abandon abandon abandon abandon"));
    }

    #[test]
    fn four_are_below() {
        assert!(!cliff_above("abandon abandon abandon abandon"));
    }

    /// Measured against the real wordlist: `correct` and `horse` are entries,
    /// `battery` and `staple` are NOT. The spec used this phrase for months as
    /// its illustration of a four-word passphrase; it is 2-of-4.
    #[test]
    fn the_famous_phrase_is_below_because_two_of_its_words_are_not_bip39() {
        assert!(bip39::Language::English.find_word("correct").is_some());
        assert!(bip39::Language::English.find_word("horse").is_some());
        assert!(bip39::Language::English.find_word("battery").is_none());
        assert!(bip39::Language::English.find_word("staple").is_none());
        assert!(!cliff_above("correct horse battery staple"));
        // Even padded past five tokens, a non-wordlist token keeps it below.
        assert!(!cliff_above("correct horse battery staple abandon abandon"));
    }

    #[test]
    fn every_user_entered_non_bip39_password_is_below() {
        for p in [
            "Tr0ub4dor&3",
            "hunter2",
            "a b c d e",
            "abandon abandon abandon abandon zzzz",
        ] {
            assert!(!cliff_above(p), "{p}");
        }
    }

    #[test]
    fn empty_is_below() {
        assert!(!cliff_above(""));
    }

    // ---- FIX_me_admission_canonical §6 (SPEC §5.3.3): admission spelling ----

    const M: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    const D: &str = "md1pqqgqpsqw3qj3kpgceney";
    const MS1: &str = "ms10entrsqq3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zyg3zym4y84zxyuwtkl";
    const MT1: &str =
        "mt1p64chqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023sdu3a3jt9kk9kf";

    fn adm() -> Admission {
        Admission::default()
    }

    /// The trimmed bluewallet-sh document (L1): a multi-line text that classifies
    /// `Descriptor`.
    fn bluewallet_doc() -> String {
        let raw = include_str!("../../testdata/descriptor_seam_vectors.json");
        let doc: serde_json::Value = serde_json::from_str(raw).unwrap();
        let input = doc["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == "formats-happy/bluewallet-sh-fixture")
            .expect("row formats-happy/bluewallet-sh-fixture")["input"]
            .as_str()
            .unwrap()
            .trim()
            .to_string();
        assert!(input.contains('\n'), "the fixture must be multi-line");
        input
    }

    fn refused(records: &[&str]) -> SyswError {
        let v: Vec<String> = records.iter().map(|s| s.to_string()).collect();
        admit_check(&v, adm()).expect_err("must be refused")
    }

    fn is_nc(e: &SyswError, idx: usize, want: Spelling) -> bool {
        matches!(e, SyswError::NotCanonical(i, w) if *i == idx && *w == want)
    }

    /// R4, L1.
    #[test]
    fn admission_refuses_a_record_with_a_line_break() {
        let m_wrapped = format!("{}\n{}", &M[..47], &M[48..]);
        let doc = bluewallet_doc();
        for r in [format!("{D}\r"), format!("\n{D}"), m_wrapped, doc] {
            assert!(
                !matches!(classify(&r), record::Class::Unknown),
                "precondition: classifies"
            );
            let e = refused(&[&r]);
            assert!(is_nc(&e, 0, Spelling::LineBreak), "{e:?}");
        }
        // Mid-record breaks in an md1 stay Unclassifiable (§7 item 3).
        for mid in [
            format!("{}\n{}", &D[..10], &D[10..]),
            format!("{}\r{}", &D[..10], &D[10..]),
        ] {
            let e = refused(&[&mid]);
            assert!(
                matches!(e, SyswError::Unclassifiable(0, UnknownReason::Unrecognised)),
                "{e:?}"
            );
        }
    }

    /// R7-R10, L2, L3.
    #[test]
    fn admission_refuses_a_padded_record() {
        for pad in [" ", "\t", "\u{a0}"] {
            for r in [format!("{pad}{D}"), format!("{D}{pad}")] {
                let e = refused(&[&r]);
                assert!(is_nc(&e, 0, Spelling::Padding), "{pad:?}: {e:?}");
            }
        }
        for plain in [MS1, MT1] {
            for r in [format!(" {plain}"), format!("{plain} ")] {
                assert!(
                    !matches!(classify(&r), record::Class::Unknown),
                    "precondition: {r} classifies"
                );
                let e = refused(&[&r]);
                assert!(is_nc(&e, 0, Spelling::Padding), "{e:?}");
            }
        }
        for r in [format!("{D} "), format!(" {D}")] {
            let e = pack(vec![r], None, ITER).unwrap_err();
            assert!(is_nc(&e, 0, Spelling::Padding), "{e:?}");
        }
        // An Unknown record keeps its more specific sentence (§7 item 3).
        let e = refused(&["text:6869 "]);
        assert!(
            matches!(
                e,
                SyswError::Unclassifiable(0, UnknownReason::NonHexBody("text:"))
            ),
            "{e:?}"
        );
    }

    /// R1-R3, L4.
    #[test]
    fn admission_refuses_a_mnemonic_without_single_space_separators() {
        let m2 = M.replacen(' ', "  ", 1);
        let mt = M.replacen(' ', "\t", 1);
        let mn = M.replacen(' ', "\u{a0}", 1);
        let all_doubled = M.replace(' ', "  ");
        for r in [m2, mt, mn, all_doubled] {
            assert!(matches!(classify(&r), record::Class::Mnemonic));
            let e = refused(&[&r]);
            assert!(is_nc(&e, 0, Spelling::MnemonicSeparator), "{e:?}");
        }
        admit_check(&[M.to_string()], adm()).expect("M itself is admitted");
    }

    /// R5, R6, L5, L6.
    #[test]
    fn admission_refuses_a_text_or_pass_body_that_is_not_utf8() {
        let e = refused(&["text:ff"]);
        assert!(is_nc(&e, 0, Spelling::NotUtf8Body("text:")), "{e:?}");
        let e = refused(&["pass:ff"]);
        assert!(is_nc(&e, 0, Spelling::NotUtf8Body("pass:")), "{e:?}");
        let e = refused(&["text:c0af"]);
        assert!(is_nc(&e, 0, Spelling::NotUtf8Body("text:")), "{e:?}");
        let six = record::encode_pass("abandon abandon abandon abandon abandon abandon");
        admit_check(&["text:6869".to_string(), (*six).clone()], adm())
            .expect("valid UTF-8 admitted");
        let tx = format!("tx:{}", TX_HEX);
        admit_check(&[tx], adm()).expect("a tx: record is bytes and stays admitted");
    }

    const TX_HEX: &str = "020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000";

    /// Rule order: LF, padding, separator, UTF-8; first failing record reported.
    #[test]
    fn admission_rule_order_is_line_break_padding_separator_utf8() {
        let m2 = M.replacen(' ', "  ", 1);
        let e = refused(&[&format!(" {m2}")]);
        assert!(is_nc(&e, 0, Spelling::Padding), "{e:?}");
        let e = refused(&[&format!("{m2}\n")]);
        assert!(is_nc(&e, 0, Spelling::LineBreak), "{e:?}");
        let e = refused(&[D, "text:6869", &m2]);
        assert!(is_nc(&e, 2, Spelling::MnemonicSeparator), "{e:?}");
    }

    /// L1 through `pack`.
    #[test]
    fn pack_refuses_a_multi_line_descriptor_document() {
        let e = pack(vec![bluewallet_doc()], None, ITER).unwrap_err();
        assert!(is_nc(&e, 0, Spelling::LineBreak), "{e:?}");
    }

    /// L2, L3 refused; L7's plain records on the wire.
    #[test]
    fn pack_refuses_a_padded_card_and_writes_the_plain_one() {
        for r in [format!("{D} "), format!(" {D}")] {
            let e = pack(vec![r], None, ITER).unwrap_err();
            assert!(is_nc(&e, 0, Spelling::Padding), "{e:?}");
        }
        let recs = vec![D.to_string(), "text:6869".to_string()];
        let blob = pack(recs.clone(), None, ITER).unwrap();
        let p = open(&blob, None).unwrap();
        assert_eq!(p.public, recs);
        assert!(
            blob.windows(D.len()).any(|w| w == D.as_bytes()),
            "the plain card is on the wire byte for byte"
        );
    }

    /// L8.
    #[test]
    fn classification_of_non_canonical_spellings_is_unchanged() {
        let m2 = M.replacen(' ', "  ", 1);
        let mt = M.replacen(' ', "\t", 1);
        let mn = M.replacen(' ', "\u{a0}", 1);
        for r in [&m2, &mt, &mn] {
            assert!(matches!(classify(r), record::Class::Mnemonic), "{r:?}");
        }
        assert!(matches!(classify(&format!("{D} ")), record::Class::MdMk));
        assert!(matches!(
            classify(&bluewallet_doc()),
            record::Class::Descriptor
        ));
        assert!(matches!(classify("text:ff"), record::Class::FreeText));
        assert!(matches!(classify("pass:ff"), record::Class::Passphrase));
    }
}
