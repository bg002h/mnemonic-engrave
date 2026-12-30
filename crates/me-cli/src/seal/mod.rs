//! `me seal` — encrypt a constellation payload for delivery to SeedHammer II
//! flash. See design/SPEC_encrypted_payload_delivery.md.

pub mod container;
pub mod crypto;
pub mod passphrase;
pub mod pubhash;
pub mod record;
pub mod titles;
pub mod uf2;
pub mod wire;

use rand::RngCore;
use zeroize::Zeroizing;

use crypto::CryptoError;
use wire::{Header, HEADER_LEN, IV_LEN, MAX_ITERATIONS, MAX_SECTION_LEN, MIN_ITERATIONS, SALT_LEN};

/// What is being sealed. `public` rides in the clear (authenticated via the
/// AAD); `secret` is encrypted.
#[derive(Clone)]
pub struct Payload {
    pub public: Vec<String>,
    pub secret: Vec<String>,
}

impl Payload {
    /// Zero the secret records in place.
    ///
    /// Separate from `Drop` so it can be **tested directly**: a test that tried
    /// to read the buffer after a drop would be reading freed memory, and a
    /// test that cannot be written soundly tends not to be written at all.
    pub fn zeroize_secret(&mut self) {
        use zeroize::Zeroize;
        for r in &mut self.secret {
            r.zeroize();
        }
        self.secret.zeroize();
    }
}

/// `Payload.secret` holds the operator's seed as plain `String`s, and a plain
/// `Vec<String>` is freed in the clear — which undid part of F-102's fix one
/// line after it was made. Found by the Phase 2 Rust-side review with a probing
/// allocator.
///
/// KNOWN RESIDUAL, stated rather than implied: this reaches the CURRENT
/// buffers. Any reallocation during construction — a `push` past capacity, a
/// `String` grown while being built — orphans an earlier array that nothing can
/// reach. That is the same unfunnelled-growth class the device side records
/// against `bip39.Parse`, and closing it needs the records to be built into
/// pre-sized `Zeroizing` buffers rather than accumulated.
impl Drop for Payload {
    fn drop(&mut self) {
        self.zeroize_secret();
    }
}

pub struct Sealed {
    pub blob: Vec<u8>,
    /// `None` when nothing was encrypted — §6.2 forbids crypto fields then, and
    /// a passphrase protecting nothing is worse than none (§9).
    pub passphrase: Option<Zeroizing<String>>,
}

#[derive(Debug)]
pub enum SealError {
    /// A record-level error with no single record to point at (the public set
    /// as a whole failed to decode).
    Record(record::RecordError),
    /// A record-level error at a known position: `index` counts from 0 within
    /// `section` (`"public"` or `"encrypted"`), the way `me sysw pack` counts
    /// (F-489) -- so an operator holding a multi-record file knows which line
    /// to remove.
    RecordAt {
        section: &'static str,
        index: usize,
        source: record::RecordError,
    },
    Container(container::ContainerError),
    /// v1: the passphrase `seal` GENERATED is not a valid mnemonic -- a bug.
    /// A caller-typed v2 passphrase that fails is [`SealError::Password`].
    Passphrase(String),
    /// An AEAD failure while sealing -- a bug.
    Crypto(CryptoError),
    Iterations(u32),
    SecretInPublic(usize),
    /// Card sets of the encrypted section that are not whole, one sentence per
    /// card ([`secret_card_faults`]).
    SecretCards(Vec<String>),
    Empty,
    TooLarge(usize),
    /// v2 (S1b §14.4): the titles record or its agreement with the seed records.
    Titles(titles::TitlesError),
    /// v2 (S1b §14.5): the n-word password's word count or a word off the
    /// list, or a `pw_form` 0 passphrase without a BIP-39 checksum: the
    /// caller's words, so invalid input.
    Password(String),
    /// v2: `pw_form` is neither 0 nor 6 to 12.
    PwForm(u8),
    /// v2: `pw_form` 6 to 12 with fewer than 600,000 iterations.
    PwFormIterations(u32),
}

impl SealError {
    /// The exit code (`SPEC_constellation_exit_codes.md` §3). Exhaustive on
    /// purpose (R13).
    ///
    /// - USAGE (64): the settings -- `--iterations` and the v2 password form.
    /// - INTERNAL (101): what `seal` cannot reach with a passphrase it
    ///   generated itself (an invalid generated passphrase, an AEAD failure).
    /// - INVALID (2): the records -- an input wrong for `seal` whatever the
    ///   flags.
    pub fn exit_code(&self) -> u8 {
        use mnemonic_io_lib::exit;
        match self {
            SealError::Iterations(_) | SealError::PwForm(_) | SealError::PwFormIterations(_) => {
                exit::USAGE
            }
            SealError::Passphrase(_) | SealError::Crypto(_) => exit::INTERNAL,
            SealError::Record(_)
            | SealError::RecordAt { .. }
            | SealError::Container(_)
            | SealError::SecretInPublic(_)
            | SealError::SecretCards(_)
            | SealError::Empty
            | SealError::TooLarge(_)
            | SealError::Titles(_)
            | SealError::Password(_) => exit::INVALID,
        }
    }
}

impl std::fmt::Display for SealError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SealError::Record(e) => write!(f, "{e}"),
            SealError::RecordAt {
                section,
                index,
                source,
            } => write!(
                f,
                "record {index} (records count from 0) in the {section} section: {source}"
            ),
            SealError::Container(e) => write!(f, "{e}"),
            SealError::Passphrase(e) => write!(f, "{e}"),
            SealError::Crypto(e) => write!(f, "{e}"),
            SealError::Iterations(n) => write!(
                f,
                "iteration count {n} out of range [{MIN_ITERATIONS}, {MAX_ITERATIONS}]"
            ),
            SealError::SecretInPublic(i) => write!(
                f,
                "record {i} is secret material and cannot ride in the public section — \
                 it would be engraved and readable in the clear (§6.3)"
            ),
            SealError::SecretCards(faults) => write!(
                f,
                "a card in the records to encrypt is not whole (records count from 0):\n    \
                 {}\n    \
                 Nothing was sealed. Add the missing strings, or leave that card out.",
                faults.join("\n    ")
            ),
            SealError::Empty => write!(f, "payload is empty"),
            SealError::TooLarge(n) => {
                write!(f, "section is {n} bytes; one payload holds at most {MAX_SECTION_LEN} bytes per section. Seal the records as two or more payloads (split the input file and run `me seal` on each part), or pack public md1/mk1 strings unsealed with `me sysw pack`")
            }
            SealError::Titles(e) => write!(f, "{e}"),
            SealError::Password(e) => write!(f, "{e}"),
            SealError::PwForm(b) => {
                write!(f, "{}", wire::WireError::PwForm(*b))
            }
            SealError::PwFormIterations(n) => {
                write!(f, "{}", wire::WireError::PwFormIterations(*n))
            }
        }
    }
}
impl std::error::Error for SealError {}

/// Seal a payload. Salt, IV and passphrase are ALWAYS freshly generated — there
/// is deliberately no public seam to supply them. One fresh salt per call means
/// one key per message, which is what makes AES-GCM's nonce requirement
/// structurally unbreakable rather than a procedural promise.
pub fn seal(mut payload: Payload, iterations: u32) -> Result<Sealed, SealError> {
    // Range-check even on the public-only path, which ignores the value: silently
    // accepting `--iterations 5` teaches the operator the flag is advisory.
    if !(MIN_ITERATIONS..=MAX_ITERATIONS).contains(&iterations) {
        return Err(SealError::Iterations(iterations));
    }
    if payload.secret.is_empty() {
        // `take` rather than a move: `Payload` implements `Drop` so its secret
        // records are scrubbed, and a type with `Drop` cannot be moved out of
        // field-wise. Taking the PUBLIC section costs nothing (it is not secret
        // and the payload is dead after this) and leaves the drop glue intact.
        // Cloning here — the compiler's suggestion — would copy the public
        // records for no reason.
        return Ok(Sealed {
            blob: seal_public_only(std::mem::take(&mut payload.public))?,
            passphrase: None,
        });
    }
    // Before a passphrase exists. A machine labels what it is given as the whole
    // card, so an incomplete one must not leave the host.
    let faults = secret_card_faults(&payload.secret);
    if !faults.is_empty() {
        return Err(SealError::SecretCards(faults));
    }
    let passphrase = passphrase::generate();
    let mut salt = [0u8; SALT_LEN];
    let mut iv = [0u8; IV_LEN];
    rand::rng().fill_bytes(&mut salt);
    rand::rng().fill_bytes(&mut iv);
    let blob = seal_deterministic(payload, iterations, salt, iv, &passphrase)?;
    Ok(Sealed {
        blob,
        passphrase: Some(passphrase),
    })
}

/// One sentence per md1 or mk1 card of the encrypted section that lacks a
/// string, in record order.
///
/// Empty when a record is not valid by itself: [`seal_deterministic`] names that
/// record, and a mistyped string must not be called a missing one. A string
/// given twice, and a whole set that does not decode, are not judged here
/// (`versioning_me_good_repeated_string_keeps_today`).
fn secret_card_faults(records: &[String]) -> Vec<String> {
    use record::RecordKind;
    use std::collections::{BTreeMap, BTreeSet};

    if records.iter().any(|r| record_or_mnemonic_err(r).is_err()) {
        return Vec::new();
    }
    // (hrp, chunk-set id, declared count) -> (first record, indexes held).
    let mut cards: BTreeMap<(char, u32, u8), (usize, BTreeSet<u8>)> = BTreeMap::new();
    for (i, r) in records.iter().enumerate() {
        let r = r.trim();
        let kind = match record::validate_record(r) {
            Ok(k @ (RecordKind::Md | RecordKind::Mk)) => k,
            _ => continue,
        };
        // A card of one string has no chunk header and lacks nothing.
        if let Ok((hrp, Some((csid, count, index)))) = record::chunk_header(r, kind) {
            let card = cards
                .entry((hrp, csid, count))
                .or_insert_with(|| (i, BTreeSet::new()));
            card.1.insert(index);
        }
    }
    let mut faults: Vec<(usize, String)> = Vec::new();
    for ((hrp, _, count), (at, held)) in cards {
        let missing: Vec<String> = (0..count)
            .filter(|index| !held.contains(index))
            .map(|index| (index + 1).to_string())
            .collect();
        if missing.is_empty() {
            continue;
        }
        let (word, verb) = if missing.len() == 1 {
            ("string", "is")
        } else {
            ("strings", "are")
        };
        faults.push((
            at,
            format!(
                "the m{hrp}1 card at record {at} has {} of its {count} strings: {word} {} \
                 {verb} missing",
                usize::from(count) - missing.len(),
                missing.join(", ")
            ),
        ));
    }
    faults.sort_unstable();
    faults.into_iter().map(|(_, sentence)| sentence).collect()
}

/// Validate the public section: no secrets, and it must decode as a card set.
fn check_public(public: &[String]) -> Result<(), SealError> {
    if public.is_empty() {
        return Ok(());
    }
    for (i, r) in public.iter().enumerate() {
        // A BIP-39 mnemonic is not a constellation record, so `validate_record`
        // reports it as non-canonical and suggests `--group-size 0` — which
        // misdiagnoses it. Check for a mnemonic first and say the real reason.
        if passphrase::is_valid(r) {
            return Err(SealError::SecretInPublic(i));
        }
        // An over-length `ms1` must be reported as a SECRET in the public
        // section, not as a length problem. §10.2.1a's rule lives inside
        // `validate_record`, so its error would otherwise propagate before
        // `is_secret()` is ever evaluated, and the operator would be told the
        // record is too long while saying nothing about their being one
        // keystroke from publishing a seed.
        //
        // Matching on the ERROR rather than pre-empting the call is what keeps
        // `validate_record` the classifier: canonical form, case and the real
        // parse are all still checked. An earlier fold pre-empted it with
        // `classify(r) == Format::Ms`, which fires on a bare two-character HRP
        // match -- so `ms1`-prefixed garbage, a space-interrupted string and an
        // uppercase-but-valid one were all relabelled "secret material",
        // replacing three accurate diagnoses to fix one. Same defect class as
        // the one being fixed.
        match record::validate_record(r) {
            Ok(k) if k.is_secret() => return Err(SealError::SecretInPublic(i)),
            Err(record::RecordError::MsTooLong(_)) => return Err(SealError::SecretInPublic(i)),
            Err(e) => {
                return Err(SealError::RecordAt {
                    section: "public",
                    index: i,
                    source: e,
                })
            }
            Ok(_) => {}
        }
    }
    let refs: Vec<&str> = public.iter().map(|s| s.trim()).collect();
    record::decode_public_set(&refs).map_err(SealError::Record)
}

/// §6.2's unencrypted shape: no key, no tag, all crypto fields zero.
pub fn seal_public_only(public: Vec<String>) -> Result<Vec<u8>, SealError> {
    check_public(&public)?;
    let pubsec = container::encode_section(&public).map_err(SealError::Container)?;
    let bytes = pubsec.as_bytes();
    if bytes.is_empty() {
        return Err(SealError::Empty);
    }
    if bytes.len() > MAX_SECTION_LEN as usize {
        return Err(SealError::TooLarge(bytes.len()));
    }
    let header = Header {
        version: wire::VERSION,
        pw_form: 0,
        iterations: 0,
        salt: [0; SALT_LEN],
        iv: [0; IV_LEN],
        pub_len: bytes.len() as u32,
        ct_len: 0,
    };
    let mut blob = Vec::with_capacity(HEADER_LEN + bytes.len());
    blob.extend_from_slice(&header.encode());
    blob.extend_from_slice(bytes);
    Ok(blob)
}

/// Deterministic seam for the canonical vectors ONLY.
///
/// `pub(crate)` and never re-exported. A public version destroys the
/// one-key-one-message property the moment a caller reuses a salt, and there is
/// no legitimate reason for a caller to choose one.
pub(crate) fn seal_deterministic(
    payload: Payload,
    iterations: u32,
    salt: [u8; SALT_LEN],
    iv: [u8; IV_LEN],
    passphrase: &str,
) -> Result<Vec<u8>, SealError> {
    if !(MIN_ITERATIONS..=MAX_ITERATIONS).contains(&iterations) {
        return Err(SealError::Iterations(iterations));
    }
    if !passphrase::is_valid(passphrase) {
        return Err(SealError::Passphrase(
            "passphrase is not a checksum-valid BIP-39 mnemonic".into(),
        ));
    }
    check_public(&payload.public)?;
    for (i, r) in payload.secret.iter().enumerate() {
        // F-489: name the record the way `sysw pack` does. `record_or_mnemonic`
        // knows nothing about position, so the index is attached here.
        record_or_mnemonic(r).map_err(|e| match e {
            SealError::Record(source) => SealError::RecordAt {
                section: "encrypted",
                index: i,
                source,
            },
            other => other,
        })?;
    }

    let pubsec: Zeroizing<String> = if payload.public.is_empty() {
        Zeroizing::new(String::new())
    } else {
        container::encode_section(&payload.public).map_err(SealError::Container)?
    };
    let secsec = container::encode_section(&payload.secret).map_err(SealError::Container)?;

    let pb = pubsec.as_bytes();
    let sb = secsec.as_bytes();
    for n in [pb.len(), sb.len()] {
        if n > MAX_SECTION_LEN as usize {
            return Err(SealError::TooLarge(n));
        }
    }
    container::check_total(&payload.public, &payload.secret).map_err(SealError::Container)?;

    let header = Header {
        version: wire::VERSION,
        pw_form: 0,
        iterations,
        salt,
        iv,
        pub_len: pb.len() as u32,
        ct_len: sb.len() as u32,
    };
    // §6.1a: AAD = header ‖ public section.
    let mut aad = Vec::with_capacity(HEADER_LEN + pb.len());
    aad.extend_from_slice(&header.encode());
    aad.extend_from_slice(pb);

    let key = crypto::derive_key(&passphrase::normalise(passphrase), &salt, iterations);
    let sealed = crypto::seal_bytes(&key, &iv, &aad, sb).map_err(SealError::Crypto)?;

    let mut blob = aad;
    blob.extend_from_slice(&sealed);
    Ok(blob)
}

/// What [`open`] returns for a payload it opened (S1b §14.7).
pub struct Opened {
    pub version: u8,
    pub pw_form: u8,
    pub public: Vec<String>,
    /// The seed records, the titles record excluded.
    pub secret: Zeroizing<Vec<String>>,
    /// The titles of a v2 payload that carries a titles record.
    pub titles: Option<Vec<String>>,
}

/// Why [`open`] refused (S1b §14.5, §14.7). The first check that fails is the
/// variant; none returns any record.
#[derive(Debug)]
pub enum OpenError {
    Wire(wire::WireError),
    /// The public section's refusals as `seal` reports them, before any KDF work.
    Public(SealError),
    /// The password's word count is not the header's `pw_form`.
    PasswordWordCount {
        got: usize,
        want: usize,
    },
    /// A password word is not on the BIP-39 English list; the position counts
    /// from 1.
    PasswordWord(usize),
    /// `pw_form` 0 and v1: not a checksum-valid BIP-39 mnemonic.
    Passphrase,
    Authentication,
    Container(container::ContainerError),
    Record {
        index: usize,
        source: record::RecordError,
    },
    Titles(titles::TitlesError),
}

impl OpenError {
    /// The exit code (`SPEC_constellation_exit_codes.md` §3) of an OPEN with a
    /// password the user typed. Exhaustive on purpose (R13).
    ///
    /// - NO (1): [`OpenError::Authentication`] -- the typed password was
    ///   compared with the container and came out no (test 4). AEAD cannot
    ///   tell a wrong password from an altered payload (ciphertext, tag or
    ///   authenticated header), so BOTH are 1, and the message names both
    ///   ("wrong password, or this payload has been altered"). An altered
    ///   payload is 2 only where it is caught before the tag: a malformed
    ///   header, section or record.
    /// - INVALID (2): everything else -- a malformed header, section or record,
    ///   or a password that is malformed before any comparison.
    pub fn exit_code(&self) -> u8 {
        use mnemonic_io_lib::exit;
        match self {
            OpenError::Authentication => exit::NO,
            OpenError::Wire(_)
            | OpenError::Public(_)
            | OpenError::PasswordWordCount { .. }
            | OpenError::PasswordWord(_)
            | OpenError::Passphrase
            | OpenError::Container(_)
            | OpenError::Record { .. }
            | OpenError::Titles(_) => exit::INVALID,
        }
    }
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::Wire(e) => write!(f, "{e}"),
            OpenError::Public(e) => write!(f, "{e}"),
            OpenError::PasswordWordCount { got, want } => write!(
                f,
                "the password has {got} words; this payload's password has {want}"
            ),
            OpenError::PasswordWord(p) => {
                write!(f, "password word {p} is not on the BIP-39 English list")
            }
            OpenError::Passphrase => {
                write!(f, "passphrase is not a checksum-valid BIP-39 mnemonic")
            }
            OpenError::Authentication => {
                write!(f, "wrong password, or this payload has been altered")
            }
            OpenError::Container(e) => write!(f, "{e}"),
            OpenError::Record { index, source } => write!(
                f,
                "record {index} (records count from 0) in the encrypted section: {source}"
            ),
            OpenError::Titles(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for OpenError {}

/// §14.5's two refusals on a `pw_form` n password, before any KDF work: the word
/// count, then each word against the BIP-39 English list (positions count from
/// 1). Returns the normalised password.
fn check_nword_password(
    password: &str,
    n: usize,
) -> Result<Zeroizing<String>, (usize, Option<usize>)> {
    let normalised = passphrase::normalise(password);
    let words: Vec<&str> = if normalised.is_empty() {
        Vec::new()
    } else {
        normalised.split(' ').collect()
    };
    if words.len() != n {
        return Err((words.len(), None));
    }
    for (i, w) in words.iter().enumerate() {
        if bip39::Language::English.find_word(w).is_none() {
            return Err((words.len(), Some(i + 1)));
        }
    }
    Ok(normalised)
}

/// The checks on an encrypted section's records, shared by [`open`] and
/// [`seal_v2`] so that a payload `open` would refuse never leaves the writer.
/// v1: every record is a constellation record or a mnemonic. v2: the same for
/// every record that does not begin `text:`, then §14.4's ten checks.
fn check_secret_section(
    records: &[String],
    v2: bool,
) -> Result<Option<Vec<String>>, SecretSectionError> {
    for (i, r) in records.iter().enumerate() {
        if v2 && r.starts_with(titles::TITLES_PREFIX) {
            continue;
        }
        record_or_mnemonic_err(r)
            .map_err(|source| SecretSectionError::Record { index: i, source })?;
    }
    if v2 {
        titles::check_titles(records).map_err(SecretSectionError::Titles)
    } else {
        Ok(None)
    }
}

enum SecretSectionError {
    Record {
        index: usize,
        source: record::RecordError,
    },
    Titles(titles::TitlesError),
}

/// Open a v1 or v2 payload (S1b §14.5, §14.7). Every refusal that needs no key
/// runs before any KDF work: the header, the public section, the password's
/// word count and words. Nothing is returned on a refusal, and the decrypted
/// section is wiped.
pub fn open(blob: &[u8], password: &str) -> Result<Opened, OpenError> {
    let header = Header::decode(blob).map_err(OpenError::Wire)?;
    let pub_len = header.pub_len as usize;
    let ct_len = header.ct_len as usize;
    let tag = if ct_len > 0 { wire::TAG_LEN } else { 0 };
    let end = HEADER_LEN + pub_len + ct_len + tag;
    if blob.len() < end {
        return Err(OpenError::Wire(wire::WireError::Truncated {
            got: blob.len(),
            need: end,
        }));
    }
    let pub_bytes = &blob[HEADER_LEN..HEADER_LEN + pub_len];
    let public = container::decode_section(pub_bytes).map_err(OpenError::Container)?;
    check_public(&public).map_err(OpenError::Public)?;
    if ct_len == 0 {
        return Ok(Opened {
            version: header.version,
            pw_form: header.pw_form,
            public,
            secret: Zeroizing::new(Vec::new()),
            titles: None,
        });
    }
    // The password, before any KDF work.
    let normalised = if header.version == wire::VERSION_V2 && header.pw_form != 0 {
        let want = usize::from(header.pw_form);
        match check_nword_password(password, want) {
            Ok(n) => n,
            Err((got, None)) => return Err(OpenError::PasswordWordCount { got, want }),
            Err((_, Some(pos))) => return Err(OpenError::PasswordWord(pos)),
        }
    } else {
        if !passphrase::is_valid(password) {
            return Err(OpenError::Passphrase);
        }
        passphrase::normalise(password)
    };
    // §6.1a: AAD = header ‖ public section, exactly the bytes read.
    let aad = &blob[..HEADER_LEN + pub_len];
    let sealed = &blob[HEADER_LEN + pub_len..end];
    let key = crypto::derive_key(&normalised, &header.salt, header.iterations);
    let plain =
        crypto::open_bytes(&key, &header.iv, aad, sealed).map_err(|_| OpenError::Authentication)?;
    let records = Zeroizing::new(container::decode_section(&plain).map_err(OpenError::Container)?);
    container::check_total(&public, &records).map_err(OpenError::Container)?;
    let v2 = header.version == wire::VERSION_V2;
    let titles = match check_secret_section(&records, v2) {
        Ok(t) => t,
        Err(SecretSectionError::Record { index, source }) => {
            return Err(OpenError::Record { index, source })
        }
        Err(SecretSectionError::Titles(e)) => return Err(OpenError::Titles(e)),
    };
    let mut secret = Zeroizing::new(Vec::with_capacity(records.len()));
    for r in records.iter() {
        if v2 && r.starts_with(titles::TITLES_PREFIX) {
            continue;
        }
        secret.push(r.clone());
    }
    Ok(Opened {
        version: header.version,
        pw_form: header.pw_form,
        public,
        secret,
        titles,
    })
}

/// Seal a v2 payload with fresh salt and IV (S1b §14.3). `words` is the
/// password: twelve checksum-valid words for `pw_form` 0, n words from the
/// BIP-39 list for `pw_form` n. `seal_v2` never generates words.
/// Like [`seal`] it refuses an md1 or mk1 card that lacks a string.
pub fn seal_v2(
    payload: Payload,
    titles: Option<Vec<String>>,
    words: &str,
    pw_form: u8,
    iterations: u32,
) -> Result<Vec<u8>, SealError> {
    let mut salt = [0u8; SALT_LEN];
    let mut iv = [0u8; IV_LEN];
    rand::rng().fill_bytes(&mut salt);
    rand::rng().fill_bytes(&mut iv);
    seal_v2_deterministic(payload, titles, words, pw_form, iterations, salt, iv)
}

/// The vectors' seam for [`seal_v2`], under §11.4's sole exemption from §7.2.
#[allow(clippy::too_many_arguments)]
pub(crate) fn seal_v2_deterministic(
    payload: Payload,
    titles: Option<Vec<String>>,
    words: &str,
    pw_form: u8,
    iterations: u32,
    salt: [u8; SALT_LEN],
    iv: [u8; IV_LEN],
) -> Result<Vec<u8>, SealError> {
    // The header's own refusals first, in the reader's order, so that a payload
    // `open` refuses at the header is never written; all before any KDF work.
    let n_word = (wire::PW_WORDS_MIN..=wire::PW_WORDS_MAX).contains(&pw_form);
    if pw_form != 0 && !n_word {
        return Err(SealError::PwForm(pw_form));
    }
    if !(MIN_ITERATIONS..=MAX_ITERATIONS).contains(&iterations) {
        return Err(SealError::Iterations(iterations));
    }
    if n_word && iterations < wire::MIN_ITERATIONS_NWORD {
        return Err(SealError::PwFormIterations(iterations));
    }
    let normalised = if n_word {
        match check_nword_password(words, usize::from(pw_form)) {
            Ok(n) => n,
            Err((got, None)) => {
                return Err(SealError::Password(format!(
                    "the password has {got} words; this payload's password has {pw_form}"
                )))
            }
            Err((_, Some(pos))) => {
                return Err(SealError::Password(format!(
                    "password word {pos} is not on the BIP-39 English list"
                )))
            }
        }
    } else {
        if !passphrase::is_valid(words) {
            // `Password`, not `Passphrase`: these words were TYPED by the
            // caller, so a bad checksum is invalid input (2). `Passphrase` is
            // kept for the v1 path, where `seal` generated the words itself.
            return Err(SealError::Password(
                "passphrase is not a checksum-valid BIP-39 mnemonic".into(),
            ));
        }
        passphrase::normalise(words)
    };
    check_public(&payload.public)?;

    // The titles record goes last, then the reader's own checks run over the
    // records as they will be read.
    let mut records: Zeroizing<Vec<String>> = Zeroizing::new(payload.secret.clone());
    if let Some(t) = &titles {
        let refs: Vec<&str> = t.iter().map(String::as_str).collect();
        records.push(titles::encode_titles(&refs).map_err(SealError::Titles)?);
    }
    if records.is_empty() {
        return Err(SealError::Empty);
    }
    check_secret_section(&records, true).map_err(|e| match e {
        SecretSectionError::Record { index, source } => SealError::RecordAt {
            section: "encrypted",
            index,
            source,
        },
        SecretSectionError::Titles(e) => SealError::Titles(e),
    })?;
    // Not in `check_secret_section`: `open` still reads what an older writer wrote.
    let faults = secret_card_faults(&records);
    if !faults.is_empty() {
        return Err(SealError::SecretCards(faults));
    }

    let pubsec: Zeroizing<String> = if payload.public.is_empty() {
        Zeroizing::new(String::new())
    } else {
        container::encode_section(&payload.public).map_err(SealError::Container)?
    };
    let secsec = container::encode_section(&records).map_err(SealError::Container)?;
    let (pb, sb) = (pubsec.as_bytes(), secsec.as_bytes());
    for n in [pb.len(), sb.len()] {
        if n > MAX_SECTION_LEN as usize {
            return Err(SealError::TooLarge(n));
        }
    }
    container::check_total(&payload.public, &records).map_err(SealError::Container)?;
    let header = Header {
        version: wire::VERSION_V2,
        pw_form,
        iterations,
        salt,
        iv,
        pub_len: pb.len() as u32,
        ct_len: sb.len() as u32,
    };
    // §6.1a: AAD = header ‖ public section.
    let mut aad = Vec::with_capacity(HEADER_LEN + pb.len());
    aad.extend_from_slice(&header.encode());
    aad.extend_from_slice(pb);
    let key = crypto::derive_key(&normalised, &salt, iterations);
    let sealed = crypto::seal_bytes(&key, &iv, &aad, sb).map_err(SealError::Crypto)?;
    let mut blob = aad;
    blob.extend_from_slice(&sealed);
    Ok(blob)
}

/// A secret-section record is a constellation record OR a BIP-39 mnemonic.
fn record_or_mnemonic(s: &str) -> Result<(), SealError> {
    record_or_mnemonic_err(s).map_err(SealError::Record)
}

/// [`record_or_mnemonic`] with the bare [`record::RecordError`], which is what
/// [`open`] reports (`OpenError::Record`).
fn record_or_mnemonic_err(s: &str) -> Result<(), record::RecordError> {
    // Keep the RecordError. It carries the "re-run with --group-size 0"
    // guidance, which is the remedy for the round-3 Critical — and the SECRET
    // section is the DEFAULT path, i.e. exactly where an operator pasting
    // `mnemonic bundle` output lands. Collapsing it into a generic message
    // loses the one sentence that tells them what to do.
    let record_err = match record::validate_record(s) {
        Ok(_) => return Ok(()),
        Err(e) => e,
    };
    if let Some(language) = passphrase::other_language(s) {
        return Err(record::RecordError::OtherLanguage(language));
    }
    // §6.4's all-lowercase rule binds BOTH sections, and §9 says `me seal` must
    // "refuse rather than emit". `passphrase::is_valid` lowercases via
    // `normalise` before parsing, so without this check an UPPERCASE mnemonic
    // validates and is then emitted verbatim by `encode_section` — the device's
    // case-sensitive parse rejects it and the operator gets "payload
    // unreadable" after a ~31 s KDF.
    if let Some(pos) = s
        .char_indices()
        .find(|(_, c)| c.is_uppercase())
        .map(|(i, _)| i)
    {
        return Err(record::RecordError::NotLowercase(pos));
    }
    // The WHITESPACE half of the argument the uppercase guard above makes.
    // `normalise` does two things — it lowercases AND it collapses whitespace
    // via `split_whitespace`, which treats runs, TAB, NBSP and every other
    // Unicode space as a separator. Only the case half was acted on, so a
    // mnemonic separated by a double space or a TAB still validates here and is
    // emitted VERBATIM by `encode_section`. The device splits on a single ASCII
    // space only (`bip39/bip39.go:289`: `bytes.SplitSeq(buf, []byte(" "))`), so
    // it refuses the backup after the ~31 s KDF and shows §6.4's "payload
    // unreadable" — which §2.2 item 4 has taught the operator to read as
    // tampering. §6.4 requires that a bundle the device will reject never leave
    // the host, so this belongs on this side.
    if let Some(pos) = non_canonical_separator(s) {
        return Err(record::RecordError::NonCanonicalSpace(pos));
    }
    if passphrase::is_valid(s) {
        // `is_valid` parses after NFKD, which maps fullwidth and U+017F
        // letters onto the English words. The device does not (ME-SH03).
        if let Some(pos) = s
            .char_indices()
            .find(|(_, c)| !c.is_ascii())
            .map(|(i, _)| i)
        {
            return Err(record::RecordError::NonAsciiWord(pos));
        }
        return Ok(());
    }
    Err(record_err)
}

/// Byte offset of the first separator the device's parser could not split on,
/// or `None` if every word is separated by exactly one ASCII space with none
/// leading or trailing.
///
/// Deliberately NOT `s != *normalise(s)`: that conflates case with spacing and
/// would report an uppercase mnemonic under a spacing error, losing the guard
/// above's position and its message.
fn non_canonical_separator(s: &str) -> Option<usize> {
    if let Some((i, _)) = s
        .char_indices()
        .find(|(_, c)| c.is_whitespace() && *c != ' ')
    {
        return Some(i);
    }
    if s.starts_with(' ') {
        return Some(0);
    }
    if s.ends_with(' ') {
        return Some(s.len() - 1);
    }
    s.find("  ")
}

#[cfg(test)]
mod v2_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    /// The variant's name. No wildcard: a new variant does not compile until
    /// it is named here, and the table test then fails until it is listed.
    fn seal_variant(e: &SealError) -> &'static str {
        match e {
            SealError::Record(_) => "Record",
            SealError::RecordAt { .. } => "RecordAt",
            SealError::Container(_) => "Container",
            SealError::Passphrase(_) => "Passphrase",
            SealError::Crypto(_) => "Crypto",
            SealError::Iterations(_) => "Iterations",
            SealError::SecretInPublic(_) => "SecretInPublic",
            SealError::SecretCards(_) => "SecretCards",
            SealError::Empty => "Empty",
            SealError::TooLarge(_) => "TooLarge",
            SealError::Titles(_) => "Titles",
            SealError::Password(_) => "Password",
            SealError::PwForm(_) => "PwForm",
            SealError::PwFormIterations(_) => "PwFormIterations",
        }
    }

    /// R13's table test: EVERY SealError variant, each with its expected
    /// code written as a literal.
    #[test]
    fn every_seal_error_maps_to_its_exit_code() {
        let table: Vec<(SealError, u8)> = vec![
            (SealError::Record(record::RecordError::NotLowercase(0)), 2),
            (
                SealError::RecordAt {
                    section: "encrypted",
                    index: 0,
                    source: record::RecordError::NotLowercase(0),
                },
                2,
            ),
            (SealError::Container(container::ContainerError::NotUtf8), 2),
            (SealError::Passphrase("x".into()), 101),
            (SealError::Crypto(CryptoError::TooShort), 101),
            (SealError::Iterations(1), 64),
            (SealError::SecretInPublic(0), 2),
            (SealError::SecretCards(vec!["x".into()]), 2),
            (SealError::Empty, 2),
            (SealError::TooLarge(1), 2),
            (SealError::Titles(titles::TitlesError::Duplicate), 2),
            (SealError::Password("x".into()), 2),
            (SealError::PwForm(9), 64),
            (SealError::PwFormIterations(1), 64),
        ];
        let names: std::collections::BTreeSet<_> =
            table.iter().map(|(e, _)| seal_variant(e)).collect();
        assert_eq!(names.len(), table.len(), "a variant is listed twice");
        assert_eq!(names.len(), 14, "the table must list every variant");
        for (e, want) in table {
            assert_eq!(e.exit_code(), want, "{e}");
        }
    }

    /// R13's table test for the OPEN side (M1): a wrong password on a
    /// well-formed container is NO (1), never INTERNAL; every other open
    /// failure is INVALID (2). Every variant, with a literal.
    #[test]
    fn every_open_error_maps_to_its_exit_code() {
        fn name(e: &OpenError) -> &'static str {
            match e {
                OpenError::Wire(_) => "Wire",
                OpenError::Public(_) => "Public",
                OpenError::PasswordWordCount { .. } => "PasswordWordCount",
                OpenError::PasswordWord(_) => "PasswordWord",
                OpenError::Passphrase => "Passphrase",
                OpenError::Authentication => "Authentication",
                OpenError::Container(_) => "Container",
                OpenError::Record { .. } => "Record",
                OpenError::Titles(_) => "Titles",
            }
        }
        let table: Vec<(OpenError, u8)> = vec![
            (OpenError::Wire(wire::WireError::TooShort(1)), 2),
            (OpenError::Public(SealError::Empty), 2),
            (OpenError::PasswordWordCount { got: 5, want: 6 }, 2),
            (OpenError::PasswordWord(1), 2),
            (OpenError::Passphrase, 2),
            (OpenError::Authentication, 1),
            (OpenError::Container(container::ContainerError::NotUtf8), 2),
            (
                OpenError::Record {
                    index: 0,
                    source: record::RecordError::NotLowercase(0),
                },
                2,
            ),
            (OpenError::Titles(titles::TitlesError::Duplicate), 2),
        ];
        let names: std::collections::BTreeSet<_> = table.iter().map(|(e, _)| name(e)).collect();
        assert_eq!(names.len(), 9, "the table must list every variant");
        for (e, want) in table {
            assert_eq!(e.exit_code(), want, "{e}");
        }
    }

    const PASS: &str = "beef beef beef beef beef beef beef beef beef beef beef beef";

    /// A checksum-valid 12-word English mnemonic, canonical form.
    const MNEMONIC: &str =
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
         abandon about";

    /// C1 from the Phase 2 Rust-side review.
    ///
    /// `passphrase::is_valid` normalises with `split_whitespace` before parsing,
    /// which collapses runs AND accepts any Unicode whitespace. `encode_section`
    /// then emits the record AS SUPPLIED. The device splits on a single ASCII
    /// space only (`bip39/bip39.go:289`, `bytes.SplitSeq(buf, []byte(" "))`), so
    /// every one of these seals cleanly and is then refused on the machine after
    /// a ~31 s KDF — surfaced as §6.4 "payload unreadable", which §2.2 item 4
    /// has taught the operator to read as TAMPERING.
    ///
    /// This is the whitespace half of the argument the uppercase guard above
    /// already makes; only the case half was acted on.
    #[test]
    fn refuses_a_mnemonic_whose_whitespace_the_device_cannot_split() {
        for (name, sep) in [
            ("double space", "  "),
            ("tab", "\t"),
            ("no-break space", "\u{00a0}"),
            ("vertical tab", "\u{000b}"),
            ("ideographic space", "\u{3000}"),
            ("newline", "\n"),
        ] {
            let m = MNEMONIC.replacen(' ', sep, 1);
            assert!(
                record_or_mnemonic(&m).is_err(),
                "{name}: sealed a mnemonic the device cannot parse"
            );
        }
        // Leading and trailing space survive `split_whitespace` too.
        assert!(
            record_or_mnemonic(&format!(" {MNEMONIC}")).is_err(),
            "leading space"
        );
        assert!(
            record_or_mnemonic(&format!("{MNEMONIC} ")).is_err(),
            "trailing space"
        );
    }

    /// The secret records must not be freed in the clear.
    ///
    /// Asserts on `zeroize_secret` rather than after a drop, because reading a
    /// buffer after its owner is dropped is reading freed memory — the test
    /// would be unsound whatever it printed.
    #[test]
    fn zeroizes_the_secret_records() {
        let mut p = Payload {
            public: vec!["md1public".to_string()],
            secret: vec![MNEMONIC.to_string(), "ms1secret".to_string()],
        };
        // Positive control: the secret really is present first, so a test that
        // passed because the vector was empty all along cannot masquerade.
        assert!(
            p.secret.iter().any(|r| r.contains("abandon")),
            "control: the payload must hold the secret before it is scrubbed"
        );
        p.zeroize_secret();
        assert!(
            p.secret.is_empty(),
            "secret records survive zeroize_secret: {:?}",
            p.secret.len()
        );
        // The public section is untouched — scrubbing must not eat the data the
        // device needs.
        assert_eq!(p.public, vec!["md1public".to_string()]);
    }

    /// ME-SH03: a mnemonic that parses only after NFKD is refused, with the
    /// byte offset of its first non-ASCII character.
    #[test]
    fn refuses_a_mnemonic_with_a_non_ascii_letter() {
        for (m, pos) in [
            (
                "legal winner thank year wave sau\u{017f}age worth useful legal winner thank yellow",
                32,
            ),
            (
                "\u{ff4c}\u{ff45}\u{ff47}\u{ff41}\u{ff4c} winner thank year wave sausage worth useful legal winner thank yellow",
                0,
            ),
        ] {
            let e = record_or_mnemonic_err(m).unwrap_err();
            assert_eq!(
                e.to_string(),
                format!(
                    "record has a non-ASCII character at byte {pos} — BIP-39 English words are \
                     plain ASCII letters, and the machine refuses this record (§6.4)"
                )
            );
        }
        assert!(record_or_mnemonic_err(
            "legal winner thank year wave sausage worth useful legal winner thank yellow"
        )
        .is_ok());
    }

    /// ME-SH03 control: the public-section guard stays on the NFKD parse, so
    /// a lookalike phrase cannot ride in the clear.
    #[test]
    fn public_guard_still_catches_a_non_ascii_mnemonic() {
        let m =
            "legal winner thank year wave sau\u{017f}age worth useful legal winner thank yellow";
        assert!(matches!(
            check_public(&[m.to_string()]),
            Err(SealError::SecretInPublic(0))
        ));
    }

    /// Control for the ME-SH03 check: a non-ASCII record that is not a
    /// mnemonic keeps its own refusal; the non-ASCII check runs only after
    /// the NFKD parse says the record is a mnemonic.
    #[test]
    fn a_non_ascii_record_that_is_not_a_mnemonic_keeps_its_own_refusal() {
        let e = record_or_mnemonic_err("caf\u{e9}").unwrap_err();
        assert!(!e.to_string().contains("non-ASCII"), "{e}");
    }

    /// Q3: the ME-SH03 check runs after the uppercase check, as the doc says
    /// (section 3.5): a fullwidth UPPERCASE phrase reports NotLowercase.
    /// Catches moving the non-ASCII check above `c.is_uppercase()`.
    #[test]
    fn a_fullwidth_uppercase_mnemonic_still_reports_not_lowercase() {
        let m = "\u{ff2c}\u{ff25}\u{ff27}\u{ff21}\u{ff2c} winner thank year wave sausage worth useful legal winner thank yellow";
        assert!(matches!(
            record_or_mnemonic_err(m).unwrap_err(),
            record::RecordError::NotLowercase(0)
        ));
    }

    /// Q4: ...and after the separator check: a phrase of plain ASCII words joined by
    /// NBSP (a web copy-paste) reports NonCanonicalSpace ("single-spaced"), not a
    /// non-ASCII letter. Catches moving the non-ASCII check above non_canonical_separator.
    #[test]
    fn an_nbsp_separated_mnemonic_reports_non_canonical_space() {
        let m = "legal\u{a0}winner thank year wave sausage worth useful legal winner thank yellow";
        assert!(matches!(
            record_or_mnemonic_err(m).unwrap_err(),
            record::RecordError::NonCanonicalSpace(5)
        ));
    }

    /// The positive control for the test above: without it, a guard that
    /// refused EVERY mnemonic would pass and would break the feature outright.
    #[test]
    fn still_accepts_a_canonical_mnemonic() {
        assert!(
            record_or_mnemonic(MNEMONIC).is_ok(),
            "canonical single-space mnemonic must still seal"
        );
    }

    fn hex(b: &[u8]) -> String {
        b.iter().fold(String::new(), |mut acc, x| {
            let _ = write!(acc, "{x:02x}");
            acc
        })
    }
    fn sha(b: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        hex(&Sha256::digest(b))
    }
    fn bacon24() -> String {
        std::iter::repeat_n("bacon", 24)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The six canonical records of the bip84 bundle for `bacon`×24.
    /// Regenerate with --group-size 0; the default (5) emits a DISPLAY form the
    /// engraver rejects. Canonical lengths: 75, 111, 80, 67, 67, 67.
    fn bip84() -> Vec<String> {
        ["ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw",
         "mk1ppz63tpqpcqjvrskewdx5fvqqvzg3vs7mpf0rz2j43zpzpxk0rtjkqkhwreqp6hm7qnp3a8wdvtz6t2k4uxu6ykwxcp9vdpxd7sdwux59575",
         "mk1ppz63tppkeg9pdvqz5744004gvzecsknw6tu25yv3exfhkl6w5zm9e4t2h36myj6e4qn5gsqw9m3r",
         "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
         "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax",
         "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd"]
        .iter().map(|s| s.to_string()).collect()
    }
    fn salt(hexpair: [u8; 2]) -> [u8; 16] {
        hexpair.repeat(8).try_into().unwrap()
    }
    fn iv(hexpair: [u8; 2]) -> [u8; 12] {
        hexpair.repeat(6).try_into().unwrap()
    }

    // ---------------------------------------------------------------------
    // The canonical-vector exporter (Plan B Phase A, Task 1).
    //
    // It lives HERE, inside `mod tests`, and not under `tests/`: an
    // integration test is a separate crate and sees only `pub` items, while
    // `seal_deterministic` is deliberately `pub(crate)` (see its doc comment)
    // and every fixture below — `PASS`, `bacon24`, `bip84`, `two_of_three`,
    // `salt`, `iv` — is private to this module. Making the seam `pub` to
    // satisfy an exporter would destroy the one-key-one-message property.
    //
    // Reusing the same fixtures the vector tests use is the point: the INPUTS
    // cannot drift from the emitted vectors either.
    // ---------------------------------------------------------------------

    /// One emitted vector. Field order here is the field order in the JSON —
    /// `serde_json` writes a derived struct in declaration order.
    #[derive(serde::Serialize)]
    struct EmittedVector {
        name: String,
        /// `null` for the unsealed shape: there is no key, so there is no
        /// passphrase.
        passphrase: Option<String>,
        iterations: u32,
        salt_hex: String,
        iv_hex: String,
        public: Vec<String>,
        secret: Vec<String>,
        /// REQUIRED, and taken from the `Header` the exporter built from the
        /// encoded sections — never re-read from `header_hex`/`blob_hex`. The
        /// Go parser's binding test asserts against these, and a value
        /// recovered from the bytes the parser just read cannot fail.
        pub_len: u32,
        ct_len: u32,
        blob_hex: String,
        blob_sha256: String,
        header_hex: String,
        derived_key_hex: Option<String>,
        tag_hex: Option<String>,
        /// `null` when `pub_len == 0` — §10.2 step 3 displays nothing then.
        pubhash_sealed: Option<String>,
        pubhash_unsealed: Option<String>,
    }

    #[derive(serde::Serialize)]
    struct EmittedVectors {
        note: String,
        spec: String,
        vectors: Vec<EmittedVector>,
    }

    /// The inputs to one vector. `passphrase: None` selects the unsealed shape,
    /// which is emitted via `seal_public_only`.
    struct VectorSpec {
        name: &'static str,
        passphrase: Option<&'static str>,
        iterations: u32,
        salt: [u8; SALT_LEN],
        iv: [u8; IV_LEN],
        public: Vec<String>,
        secret: Vec<String>,
    }

    const VECTORS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/seal_vectors.json");
    const EMIT_CMD: &str =
        "ME_EMIT_VECTORS=1 cargo test -p mnemonic-engrave --lib seal::tests::emit_vectors";

    fn build_vectors() -> EmittedVectors {
        let all = bip84();
        let tot = two_of_three();
        let g_public: Vec<String> = tot
            .iter()
            .filter(|r| !r.starts_with("ms1"))
            .cloned()
            .collect();
        let g_secret: Vec<String> = tot
            .iter()
            .filter(|r| r.starts_with("ms1"))
            .cloned()
            .collect();

        let specs: Vec<VectorSpec> = vec![
            VectorSpec {
                name: "A",
                passphrase: Some(PASS),
                iterations: 100_000,
                salt: salt([0xbe, 0xef]),
                iv: iv([0xba, 0xc0]),
                public: vec![],
                secret: vec![bacon24()],
            },
            VectorSpec {
                name: "B",
                passphrase: Some(PASS),
                iterations: 100_001,
                salt: salt([0xbe, 0xef]),
                iv: iv([0xba, 0xc0]),
                public: vec![],
                secret: vec![bacon24()],
            },
            VectorSpec {
                name: "C",
                passphrase: Some(PASS),
                iterations: 100_000,
                salt: salt([0xbe, 0xad]),
                iv: iv([0xca, 0xfe]),
                public: vec![],
                secret: all.clone(),
            },
            VectorSpec {
                name: "D",
                passphrase: Some(PASS),
                iterations: 100_000,
                salt: salt([0xd0, 0x0d]),
                iv: iv([0xf0, 0x0d]),
                public: all[1..].to_vec(),
                secret: vec![all[0].clone()],
            },
            // E is the UNSEALED shape and is emitted via `seal_public_only`,
            // not `seal_deterministic`: no passphrase, no key, no tag, and
            // §6.2 requires iterations/salt/iv to be zero.
            VectorSpec {
                name: "E",
                passphrase: None,
                iterations: 0,
                salt: [0u8; SALT_LEN],
                iv: [0u8; IV_LEN],
                public: all[1..].to_vec(),
                secret: vec![],
            },
            VectorSpec {
                name: "F",
                passphrase: Some(PASS),
                iterations: 100_000,
                salt: salt([0xf0, 0x0d]),
                iv: iv([0xbe, 0xef]),
                public: vec![],
                secret: tot.clone(),
            },
            VectorSpec {
                name: "G",
                passphrase: Some(PASS),
                iterations: 100_000,
                salt: salt([0xab, 0xcd]),
                iv: iv([0x12, 0x34]),
                public: g_public,
                secret: g_secret,
            },
        ];

        let mut vectors = Vec::with_capacity(specs.len());
        for VectorSpec {
            name,
            passphrase: pass,
            iterations,
            salt: s,
            iv: i,
            public,
            secret,
        } in specs
        {
            let blob = if secret.is_empty() {
                seal_public_only(public.clone()).expect("vector must seal")
            } else {
                seal_deterministic(
                    Payload {
                        public: public.clone(),
                        secret: secret.clone(),
                    },
                    iterations,
                    s,
                    i,
                    pass.expect("a sealed vector needs a passphrase"),
                )
                .expect("vector must seal")
            };

            // Build the header from the ENCODED SECTIONS, independently of the
            // blob. `pub_len`/`ct_len` must be a claim about what was sealed,
            // not a re-read of the bytes a parser is about to be tested on.
            let pubsec = if public.is_empty() {
                Zeroizing::new(String::new())
            } else {
                container::encode_section(&public).expect("public section must encode")
            };
            let secsec = if secret.is_empty() {
                Zeroizing::new(String::new())
            } else {
                container::encode_section(&secret).expect("secret section must encode")
            };
            let header = Header {
                version: wire::VERSION,
                pw_form: 0,
                iterations,
                salt: s,
                iv: i,
                pub_len: pubsec.len() as u32,
                ct_len: secsec.len() as u32,
            };

            let (pubhash_sealed, pubhash_unsealed) = if public.is_empty() {
                (None, None)
            } else {
                let refs: Vec<&str> = public.iter().map(|r| r.as_str()).collect();
                (
                    Some(hex(&pubhash::public_data_hash(&refs, true))),
                    Some(hex(&pubhash::public_data_hash(&refs, false))),
                )
            };

            vectors.push(EmittedVector {
                name: name.to_string(),
                passphrase: pass.map(|p| p.to_string()),
                iterations,
                salt_hex: hex(&s),
                iv_hex: hex(&i),
                public,
                secret,
                pub_len: header.pub_len,
                ct_len: header.ct_len,
                blob_hex: hex(&blob),
                blob_sha256: sha(&blob),
                header_hex: hex(&header.encode()),
                derived_key_hex: pass.map(|p| {
                    hex(&*crypto::derive_key(
                        &passphrase::normalise(p),
                        &s,
                        iterations,
                    ))
                }),
                tag_hex: if header.ct_len > 0 {
                    Some(hex(&blob[blob.len() - wire::TAG_LEN..]))
                } else {
                    None
                },
                pubhash_sealed,
                pubhash_unsealed,
            });
        }

        EmittedVectors {
            note: format!(
                "Generated by `{EMIT_CMD}`. Normative source: crates/me-cli/src/seal/. \
                 Do not hand-edit."
            ),
            spec: "SPEC_encrypted_payload_delivery.md".to_string(),
            vectors,
        }
    }

    /// Emits `testdata/seal_vectors.json` under `ME_EMIT_VECTORS=1`; otherwise
    /// asserts the committed file still matches, so drift in EITHER direction
    /// fails the suite.
    #[test]
    fn emit_vectors() {
        let json = serde_json::to_string_pretty(&build_vectors()).unwrap() + "\n";
        if std::env::var("ME_EMIT_VECTORS").as_deref() == Ok("1") {
            let path = std::path::Path::new(VECTORS_PATH);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, &json).unwrap();
            return;
        }
        let on_disk = std::fs::read_to_string(VECTORS_PATH)
            .unwrap_or_else(|e| panic!("{VECTORS_PATH}: {e} — regenerate with `{EMIT_CMD}`"));
        assert!(
            on_disk == json,
            "{VECTORS_PATH} is stale ({} bytes on disk, {} generated). \
             It is generated, never hand-edited: regenerate with `{EMIT_CMD}`.",
            on_disk.len(),
            json.len()
        );
    }

    #[test]
    fn vector_a_bacon24_fully_encrypted() {
        let b = seal_deterministic(
            Payload {
                public: vec![],
                secret: vec![bacon24()],
            },
            100_000,
            salt([0xbe, 0xef]),
            iv([0xba, 0xc0]),
            PASS,
        )
        .unwrap();
        assert_eq!(b.len(), 211);
        assert_eq!(
            sha(&b),
            "6707c20e7967e80e4cd4cb6dbe05e681d56c722320aa8213886c05a31e94def0"
        );
    }

    /// Identical to A except iterations. The ONLY test that catches a hardcoded
    /// count: the altered-header negative mismatches on AAD regardless.
    #[test]
    fn vector_b_differs_only_in_iterations() {
        let b = seal_deterministic(
            Payload {
                public: vec![],
                secret: vec![bacon24()],
            },
            100_001,
            salt([0xbe, 0xef]),
            iv([0xba, 0xc0]),
            PASS,
        )
        .unwrap();
        assert_eq!(
            sha(&b),
            "25fc2eaf950c9455497dc18eea6a93f5a54463a471cd15a4f8f327d13c7fea4c"
        );
    }

    #[test]
    fn vector_c_full_bundle_encrypted() {
        let b = seal_deterministic(
            Payload {
                public: vec![],
                secret: bip84(),
            },
            100_000,
            salt([0xbe, 0xad]),
            iv([0xca, 0xfe]),
            PASS,
        )
        .unwrap();
        assert_eq!(b.len(), 546);
        assert_eq!(
            sha(&b),
            "a4075e9611776a2117b85949da00532a083583417d72f54127d52d0ad08d54c3"
        );
    }

    /// MIXED: 5 public cards in the AAD, ms1 encrypted.
    #[test]
    fn vector_d_mixed() {
        let all = bip84();
        let b = seal_deterministic(
            Payload {
                public: all[1..].to_vec(),
                secret: vec![all[0].clone()],
            },
            100_000,
            salt([0xd0, 0x0d]),
            iv([0xf0, 0x0d]),
            PASS,
        )
        .unwrap();
        assert_eq!(b.len(), 545);
        assert_eq!(
            sha(&b),
            "476082fe0c062a325ca9e8aee8d1e7dff869e836e5f4e68dd9482032bf58400c"
        );
    }

    /// PUBLIC-ONLY: no key, no tag, no passphrase.
    #[test]
    fn vector_e_public_only() {
        let all = bip84();
        let b = seal_public_only(all[1..].to_vec()).unwrap();
        assert_eq!(b.len(), 454);
        assert_eq!(
            sha(&b),
            "1113515cb350eab86b697356cd0a8876fefeaeaf33a0b484a918de3ecae38f78"
        );
        // §6.2: the crypto fields must be zero.
        assert_eq!(&b[9..11], &[0, 0]);
        assert!(
            b[12..44].iter().all(|&x| x == 0),
            "iterations, salt and iv must be zero"
        );
        assert_eq!(&b[48..52], &[0, 0, 0, 0], "ct_len must be zero");
    }

    /// A public section spanning FOUR CARDS: one `md1` card chunked six ways
    /// (csid 831896) plus three `mk1` cards of two chunks each (153720, 153721,
    /// 153723) — one per cosigner. Those csids are measured on BOTH sides and
    /// agree: `mk.ParseHeader` (device) and `StringLayerHeader::from_5bit_symbols`
    /// (host) return the same values, and the records reproduce byte-identically
    /// across `mnemonic bundle` runs. The only vector that catches an
    /// implementation grouping by HRP instead of by `(HRP, chunk_set_id)`;
    /// D and E carry one card per HRP, F is `pub_len = 0`.
    ///
    /// The structural rule, verified rather than assumed: **one `mk1` card per
    /// cosigner, one `md1` card chunked as the policy requires.** An earlier
    /// draft said "six cards", generalising "three cosigners" onto both halves.
    #[test]
    fn vector_g_multisig_public_section_spans_four_cards() {
        let recs = two_of_three();
        let public: Vec<String> = recs
            .iter()
            .filter(|r| !r.starts_with("ms1"))
            .cloned()
            .collect();
        let secret: Vec<String> = recs
            .iter()
            .filter(|r| r.starts_with("ms1"))
            .cloned()
            .collect();
        assert_eq!((public.len(), secret.len()), (12, 3));

        // SPEC §11.4 vector G publishes a §6.6 hash and the Go port (Plan B)
        // binds to it. `pubhash`'s own literals cover only D and E, whose public
        // sections hold one card per HRP — G is the only published value over a
        // MULTI-CARD public section, i.e. the one that moves if record ordering
        // or the count byte is ever disturbed by the grouping logic.
        // Value taken from the spec table, not from this implementation's output.
        let g_refs: Vec<&str> = public.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            pubhash::format_hash(&pubhash::public_data_hash(&g_refs, true)),
            "c02a ee8c 591b 0517 15c0 d326 fcc0 4927",
            "vector G's §6.6 hash (SPEC §11.4)"
        );

        let b = seal_deterministic(
            Payload { public, secret },
            100_000,
            salt([0xab, 0xcd]),
            iv([0x12, 0x34]),
            PASS,
        )
        .unwrap();
        assert_eq!(b.len(), 1401);
        assert_eq!(
            sha(&b),
            "8dd2e9e2507a5fbc8067985fa64a571b450f65c959d4e4ac85a82f5492df7845"
        );
    }

    /// THREE secret records. Without this a singular implementation of the
    /// session flow passes A–E and every negative.
    #[test]
    fn vector_f_two_of_three_multisig() {
        let recs = two_of_three();
        assert_eq!(recs.len(), 15);
        assert_eq!(recs.iter().filter(|r| r.starts_with("ms1")).count(), 3);
        let b = seal_deterministic(
            Payload {
                public: vec![],
                secret: recs,
            },
            100_000,
            salt([0xf0, 0x0d]),
            iv([0xbe, 0xef]),
            PASS,
        )
        .unwrap();
        assert_eq!(b.len(), 1402);
        assert_eq!(
            sha(&b),
            "b5907319d96e40464c966450db9861a6aa679cb25196c725fc78be887668bc60"
        );
    }

    /// §11.1 "Round-trip seal/open" and §11.4 "each vector round-trips to its
    /// exact records". Pinning blob sha256s alone proves the bytes are STABLE,
    /// not that they are PARSEABLE — without this the Go port is the first
    /// consumer to discover a malformed blob, and vector B's whole purpose
    /// (catching a hardcoded iteration count ON DECRYPT) is only half-realised.
    fn open_vector(blob: &[u8], expect: &[String]) {
        let h = wire::Header::decode(blob).expect("header must parse");
        let split = HEADER_LEN + h.pub_len as usize;
        let key = crypto::derive_key(&passphrase::normalise(PASS), &h.salt, h.iterations);
        let pt = crypto::open_bytes(&key, &h.iv, &blob[..split], &blob[split..])
            .expect("vector must decrypt");
        assert_eq!(
            std::str::from_utf8(&pt)
                .unwrap()
                .split('\n')
                .collect::<Vec<_>>(),
            expect.iter().map(|s| s.as_str()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn every_encrypted_vector_round_trips() {
        let all = bip84();
        open_vector(
            &seal_deterministic(
                Payload {
                    public: vec![],
                    secret: vec![bacon24()],
                },
                100_000,
                salt([0xbe, 0xef]),
                iv([0xba, 0xc0]),
                PASS,
            )
            .unwrap(),
            &[bacon24()],
        );
        open_vector(
            &seal_deterministic(
                Payload {
                    public: vec![],
                    secret: vec![bacon24()],
                },
                100_001,
                salt([0xbe, 0xef]),
                iv([0xba, 0xc0]),
                PASS,
            )
            .unwrap(),
            &[bacon24()],
        );
        open_vector(
            &seal_deterministic(
                Payload {
                    public: vec![],
                    secret: all.clone(),
                },
                100_000,
                salt([0xbe, 0xad]),
                iv([0xca, 0xfe]),
                PASS,
            )
            .unwrap(),
            &all,
        );
        open_vector(
            &seal_deterministic(
                Payload {
                    public: all[1..].to_vec(),
                    secret: vec![all[0].clone()],
                },
                100_000,
                salt([0xd0, 0x0d]),
                iv([0xf0, 0x0d]),
                PASS,
            )
            .unwrap(),
            &[all[0].clone()],
        );
        open_vector(
            &seal_deterministic(
                Payload {
                    public: vec![],
                    secret: two_of_three(),
                },
                100_000,
                salt([0xf0, 0x0d]),
                iv([0xbe, 0xef]),
                PASS,
            )
            .unwrap(),
            &two_of_three(),
        );
    }

    /// §11.4: "any byte of D's public section flipped → AEAD tag mismatch —
    /// this is what proves the AAD covers the cleartext section."
    ///
    /// Task 2's `open_fails_on_tampered_aad` does NOT prove this: it swaps
    /// `b"aad-one"` for `b"aad-two"`, which only shows the `Payload{aad}` field
    /// is wired up. An implementation setting `aad = header` alone would pass it.
    #[test]
    fn flipping_a_public_section_byte_fails_the_tag() {
        let all = bip84();
        let blob = seal_deterministic(
            Payload {
                public: all[1..].to_vec(),
                secret: vec![all[0].clone()],
            },
            100_000,
            salt([0xd0, 0x0d]),
            iv([0xf0, 0x0d]),
            PASS,
        )
        .unwrap();
        let h = wire::Header::decode(&blob).unwrap();
        let split = HEADER_LEN + h.pub_len as usize;
        // First and last byte of the public section.
        for off in [HEADER_LEN, split - 1] {
            let mut bad = blob.clone();
            bad[off] ^= 0x01;
            let key = crypto::derive_key(&passphrase::normalise(PASS), &h.salt, h.iterations);
            assert!(
                crypto::open_bytes(&key, &h.iv, &bad[..split], &bad[split..]).is_err(),
                "flipping public-section byte {off} must fail the tag"
            );
        }
    }

    /// §11.4: `iterations` altered 100000 → 100002 on vector A. **Not 50000** —
    /// that is rejected by §6.2's floor before any tag work, so it proves
    /// nothing about the AAD.
    #[test]
    fn altering_iterations_in_the_header_fails_the_tag() {
        let blob = seal_deterministic(
            Payload {
                public: vec![],
                secret: vec![bacon24()],
            },
            100_000,
            salt([0xbe, 0xef]),
            iv([0xba, 0xc0]),
            PASS,
        )
        .unwrap();
        let mut bad = blob.clone();
        bad[12..16].copy_from_slice(&100_002u32.to_be_bytes());
        let h = wire::Header::decode(&bad).expect("100002 is inside §6.2's range");
        let key = crypto::derive_key(&passphrase::normalise(PASS), &h.salt, h.iterations);
        assert!(crypto::open_bytes(&key, &h.iv, &bad[..HEADER_LEN], &bad[HEADER_LEN..]).is_err());
    }

    /// The count cap refuses a section that holds more than `MAX_RECORDS`
    /// records, before the byte cap is consulted. Match the specific error.
    #[test]
    fn refuses_more_than_max_records_in_one_section() {
        let all = bip84();
        let n = container::MAX_RECORDS + 1;
        let secret: Vec<String> = std::iter::repeat_n(all[0].clone(), n).collect();
        assert!(matches!(
            seal(Payload { public: vec![], secret }, 300_000),
            Err(SealError::Container(container::ContainerError::RecordCount(m))) if m == n
        ));
    }

    /// Nothing else catches a frozen salt: the round-trip test and every fixed-salt
    /// vector pass under one.
    #[test]
    fn two_seals_of_the_same_payload_differ_everywhere() {
        let p = || Payload {
            public: vec![],
            secret: vec![bacon24()],
        };
        let a = seal(p(), 300_000).unwrap();
        let b = seal(p(), 300_000).unwrap();
        assert_ne!(a.blob, b.blob);
        assert_ne!(a.blob[16..32], b.blob[16..32], "salt must be fresh");
        assert_ne!(a.blob[32..44], b.blob[32..44], "iv must be fresh");
        // Option<Zeroizing<String>> — as_deref(), not `*`, which does not compile.
        assert_ne!(
            a.passphrase.as_deref(),
            b.passphrase.as_deref(),
            "passphrase must be fresh"
        );
    }

    /// Two vectors sharing a (key, iv) pair would be GCM nonce reuse in our own
    /// test data — the mistake caught in an earlier draft of vector C.
    #[test]
    fn no_two_vectors_share_a_key_iv_pair() {
        use crate::seal::crypto::derive_key;
        let pairs = [
            (
                hex(&*derive_key(PASS, &salt([0xbe, 0xef]), 100_000)),
                "bac0".repeat(6),
            ),
            (
                hex(&*derive_key(PASS, &salt([0xbe, 0xef]), 100_001)),
                "bac0".repeat(6),
            ),
            (
                hex(&*derive_key(PASS, &salt([0xbe, 0xad]), 100_000)),
                "cafe".repeat(6),
            ),
            (
                hex(&*derive_key(PASS, &salt([0xd0, 0x0d]), 100_000)),
                "f00d".repeat(6),
            ),
            (
                hex(&*derive_key(PASS, &salt([0xf0, 0x0d]), 100_000)),
                "beef".repeat(6),
            ),
        ];
        assert_eq!(
            pairs.iter().collect::<std::collections::HashSet<_>>().len(),
            pairs.len()
        );
    }

    #[test]
    fn refuses_a_secret_in_the_public_section() {
        let all = bip84();
        assert!(matches!(
            seal(
                Payload {
                    public: vec![all[0].clone()],
                    secret: vec![]
                },
                300_000
            ),
            Err(SealError::SecretInPublic(_))
        ));
    }

    /// An over-length `ms1` in the PUBLIC section must be reported as a secret,
    /// not as a length problem.
    ///
    /// Both refuse, so nothing leaks either way — this pins WHICH REASON the
    /// operator is told, and the suppressed one is the one that matters. §10.2.1a's
    /// length rule lives inside `validate_record`, so its error propagates through
    /// `check_public`'s `?` before `is_secret()` is ever evaluated. Measured on the
    /// real binary before the fix:
    ///
    ///   "this codex32 secret is 91 characters; the machine can engrave at most 90"
    ///
    /// which says nothing about the operator being one keystroke from publishing a
    /// seed in the clear. After:
    ///
    ///   "record 0 is secret material and cannot ride in the public section"
    ///
    /// Mutation this pins: delete the `classify(r) == Format::Ms` guard from
    /// `check_public` — the assertion then sees `SealError::RecordAt` instead.
    #[test]
    fn an_overlong_ms1_in_public_is_reported_as_a_secret_not_as_too_long() {
        // 91 characters: one past §10.2.1a's engraveable limit, and a secret.
        const MS1_91: &str =
            "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq2uk6ly9a0dmw4";
        assert_eq!(MS1_91.len(), 91, "fixture is not 91 characters");

        match seal(
            Payload {
                public: vec![MS1_91.to_string()],
                secret: vec![],
            },
            300_000,
        ) {
            Err(SealError::SecretInPublic(0)) => {}
            Err(other) => panic!(
                "over-length ms1 in --plaintext reported as {other:?}; the operator needs \
                 to hear that it is a SEED about to ship in the clear, not that it is too \
                 long"
            ),
            Ok(_) => panic!("an ms1 in the public section must be refused"),
        }
    }

    #[test]
    fn refuses_an_undecodable_public_set() {
        let all = bip84();
        // One md1 chunk of three: BCH-valid, but the set does not decode.
        assert!(seal(
            Payload {
                public: vec![all[3].clone()],
                secret: vec![]
            },
            300_000
        )
        .is_err());
    }

    /// §11.4: the checksum gate runs BEFORE the KDF. On device that is 1 s
    /// versus 31 s.
    #[test]
    fn refuses_an_invalid_passphrase_without_running_the_kdf() {
        let start = std::time::Instant::now();
        let r = seal_deterministic(
            Payload {
                public: vec![],
                secret: vec![bacon24()],
            },
            2_000_000,
            salt([0xbe, 0xef]),
            iv([0xba, 0xc0]),
            &"abandon ".repeat(12),
        );
        assert!(matches!(r, Err(SealError::Passphrase(_))));
        assert!(
            start.elapsed() < std::time::Duration::from_millis(200),
            "2M rounds cannot finish that fast — the gate must precede the KDF"
        );
    }

    /// Kills the mutation that deletes `record_or_mnemonic`'s lowercase check.
    /// An earlier draft listed the killer as a manual `me seal "BACON …"`
    /// invocation rather than a test — and deleting the guard left all 166 tests
    /// green. Every mutation row must name a real test function.
    #[test]
    fn refuses_an_uppercase_bip39_mnemonic() {
        let upper = bacon24().to_uppercase();
        assert!(matches!(
            seal_deterministic(
                Payload {
                    public: vec![],
                    secret: vec![upper]
                },
                100_000,
                salt([0xbe, 0xef]),
                iv([0xba, 0xc0]),
                PASS
            ),
            Err(SealError::RecordAt {
                source: record::RecordError::NotLowercase(_),
                ..
            })
        ));
    }

    /// The guard sits above `seal()`'s public-only early return, so it binds
    /// that path too. Without this case, moving the check below the early
    /// return leaves the suite green — both other iteration tests take the
    /// secret path.
    #[test]
    fn refuses_out_of_range_iterations_on_the_public_only_path() {
        let all = bip84();
        assert!(matches!(
            seal(
                Payload {
                    public: all[1..].to_vec(),
                    secret: vec![]
                },
                5
            ),
            Err(SealError::Iterations(5))
        ));
    }

    #[test]
    fn refuses_out_of_range_iterations() {
        for bad in [0u32, 99_999, 2_000_001, u32::MAX] {
            assert!(
                matches!(
                    seal_deterministic(
                        Payload {
                            public: vec![],
                            secret: vec![bacon24()]
                        },
                        bad,
                        salt([0xbe, 0xef]),
                        iv([0xba, 0xc0]),
                        PASS
                    ),
                    Err(SealError::Iterations(_))
                ),
                "iterations {bad}"
            );
        }
    }

    /// The 15 records of a 2-of-3 wsh-sortedmulti bundle. Regenerate with:
    ///   mnemonic bundle --network mainnet --template wsh-sortedmulti --threshold 2 \
    ///     --group-size 0 --slot "@0.phrase=<bacon x24>" \
    ///     --slot "@1.phrase=<abandon x23 art>" --slot "@2.phrase=<zoo x23 vote>"
    /// Lengths: 75,75,75,111,80,111,80,111,80,88,88,88,88,88,82
    fn two_of_three() -> Vec<String> {
        let v: Vec<String> = [
         "ms10entrsqqg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9pzs3gg5y2z9q5f042qmrw90mw",
         "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqcwugpdxtfme2w",
         "ms10entrsqrllllllllllllllllllllllllllllllllllllllllllllllllll7ydtcvhdp9ycqe",
         "mk1ppykrepqpcq7wpeqfjdx5fvqquzg3vs75yqgvu4nmzdp9frd6dzth6a6dsg03a7vumxauudheg9tjlrm6mxahd48msp02nq7wqwayln98amp",
         "mk1ppykrepp3yf2gzjrpfh83newqkzry9xqtm5a37kg9scthssphh8w39ljm4sfgjawuyryqv6sc4sgw",
         "mk1ppykrcpqpcq7wpeqf32rd4eyquzg3vs7ywjkjdn9an6vn9sedxphuj8wcmw78nl0r9ehzrnj9vuvr66sqlhmpglkpcp56kyecnzjtdtrpr5n",
         "mk1ppykrcppwhf275nspy2kuejptvkr8mpxpfc9k0npz4qm5c2vrklcjzwnpvmy62spe2pd025eqwsq6",
         "mk1ppykrmpqpcq7wpeqfsjycfn6quzg3vs7ujg96e4lt4g2xsz5eedqn0g3k0wnjvxegmd5f8g9guwsg7ppsn7nsjy07cppzld73q720qe0cqys",
         "mk1ppykrmppp30ds5npf4n2qrlkahdv56nvrdsmhf7tgzwa0g9m9hq7vt7uh8gl4aekcv2v9zea4v8h5",
         "md1pukxvpgqyz80tcggqpsgwzyxp0nzdx5fvq25xmtjfzgnpx0g670cqqqqqq9nmzdp9frd6dzgrc4d9ljkmuaul",
         "md1pukxvpg8h6a6dsg03a7vumxauudheg9tjlrm6mxahd48msp0tzgj5s9yxznw0r8jupvyxg2vg0vyz6xqkwjhc",
         "md1pukxvpggqhhfmravstpsh0pqr0wwaztl9h2qqqqqqxtm85extpj6vr0eywa3kau0877xtnwy2mrn478tj8tha",
         "md1pukxvpgv88y2ecc844qpl0kz3lvrsrf46a9t6jwqy32mnxg9djcvlvyc98qke7vy25rwnpfskhm2367zw3l8x",
         "md1pukxvpgswmlzgf6v9cqqqqqqhaw4pg6q2n895zdazxea6wfsm9rdk3yaq4r36prcyxz06wzgd659npxyfdput",
         "md1pukxvpg53lmqyygvtmv9yc2dv6sqlahdmt9x5mqmvxa60j6qnht6pwedc8nzlh9eqq6dtgvrxq8m45t",
        ].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            v.iter().map(|r| r.len()).collect::<Vec<_>>(),
            vec![75, 75, 75, 111, 80, 111, 80, 111, 80, 88, 88, 88, 88, 88, 82],
            "vector F records are not canonical — did you use --group-size 0?"
        );
        assert_eq!(v.iter().filter(|r| r.starts_with("ms1")).count(), 3);
        v
    }

    // ---- architect seal-record-cap-1213 rows ----
    fn arch_lines(s: &str) -> Vec<String> {
        s.lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// RED on MAX_RECORDS = 24: the repo's own 7-key rcw wrapper (5 md1 + 21 mk1)
    /// is refused for its count although its section is 2,185 bytes.
    #[test]
    fn arch_seven_key_rcw_wrapper_seals() {
        let recs = arch_lines(include_str!("../../testdata/arch-rcw-tr-26.txt"));
        assert_eq!(recs.len(), 26);
        let r = seal(
            Payload {
                public: vec![],
                secret: recs,
            },
            100_000,
        );
        assert!(r.is_ok(), "{:?}", r.err());
    }

    /// The largest wallet the byte cap admits: 30 keys, 95 records, 8,021 bytes.
    #[test]
    fn arch_thirty_key_wallet_seals() {
        let recs = arch_lines(include_str!("../../testdata/arch-tr-30key.txt"));
        assert_eq!(recs.len(), 95);
        let r = seal(
            Payload {
                public: vec![],
                secret: recs,
            },
            100_000,
        );
        assert!(r.is_ok(), "{:?}", r.err());
    }

    /// 31 keys, 98 records, 8,286 bytes: the byte cap is the bound, and its
    /// refusal names the remedy.
    #[test]
    fn arch_thirty_one_keys_hit_the_byte_cap_with_a_remedy() {
        let recs = arch_lines(include_str!("../../testdata/arch-tr-31key.txt"));
        assert_eq!(recs.len(), 98);
        let Err(e) = seal(
            Payload {
                public: vec![],
                secret: recs,
            },
            100_000,
        ) else {
            panic!("31 keys sealed")
        };
        assert!(matches!(e, SealError::TooLarge(8286)), "{e:?}");
        let text = e.to_string();
        assert!(text.contains("8286 bytes"), "{text}");
        assert!(text.contains("two or more"), "{text}");
    }

    #[test]
    fn seal_writers_accept_8191_and_refuse_8192_section_bytes() {
        // Standalone, decodable md1 cards from bundle.rs. Including one LF
        // per card except the last gives 256*31 + 8*32 - 1 = 8191 bytes.
        let small = "md1pqpm6jzzqqvz9qp0362q5686vfy";
        let large = "md1pqztvyyy4qqxpsq5w34rma4agd0e";
        let mut section = vec![small.to_owned(); 256];
        section.extend(vec![large.to_owned(); 8]);
        for bytes in [8191, 8192] {
            assert_eq!(container::encode_section(&section).unwrap().len(), bytes);
            let payload = Payload {
                public: Vec::new(),
                secret: section.clone(),
            };
            for (writer, result) in [
                ("public", seal_public_only(section.clone())),
                ("v1", seal(payload.clone(), MIN_ITERATIONS).map(|s| s.blob)),
                ("v2", seal_v2(payload, None, PASS, 0, MIN_ITERATIONS)),
            ] {
                if bytes == 8191 {
                    let blob = result.unwrap_or_else(|e| panic!("{writer}: {e}"));
                    let h = Header::decode(&blob).unwrap();
                    assert_eq!(h.pub_len + h.ct_len, 8191, "{writer}");
                } else {
                    assert!(matches!(result, Err(SealError::TooLarge(8192))), "{writer}");
                }
            }
            section[0] = large.to_owned();
        }
    }

    #[test]
    fn open_public_only_checks_count_before_record_admission() {
        // As in the mixed-section count fixture, short records reach the
        // count boundary within the byte budget, then fail classification.
        for n in [container::MAX_RECORDS, container::MAX_RECORDS + 1] {
            let body = vec!["x"; n].join("\n");
            let mut blob = Header {
                version: wire::VERSION,
                pw_form: 0,
                iterations: 0,
                salt: [0; SALT_LEN],
                iv: [0; IV_LEN],
                pub_len: body.len() as u32,
                ct_len: 0,
            }
            .encode()
            .to_vec();
            blob.extend_from_slice(body.as_bytes());
            let e = open(&blob, "").err().unwrap();
            if n == container::MAX_RECORDS {
                assert!(
                    matches!(e, OpenError::Public(SealError::RecordAt { index: 0, .. })),
                    "{e:?}"
                );
            } else {
                assert!(
                    matches!(e, OpenError::Container(container::ContainerError::RecordCount(m)) if m == n),
                    "{e:?}"
                );
            }
        }
    }

    /// No section of records that classify can reach the count cap before the
    /// byte cap: the shortest classifiable record is 16 bytes (md1 + 13-symbol
    /// checksum), so an 8,191-byte section holds at most 481 of them, and two
    /// sections at most 962.
    #[test]
    fn arch_count_cap_is_above_any_byte_legal_payload() {
        assert_eq!(container::MAX_RECORDS, 1024);
        let per_section = (MAX_SECTION_LEN as usize + 1) / (16 + 1);
        assert_eq!(per_section, 481);
        assert!(
            2 * per_section < container::MAX_RECORDS,
            "{}",
            container::MAX_RECORDS
        );
    }

    /// T-COUNT of FIX_me_seal_record_cap §4, whole string.
    #[test]
    fn record_count_refusal_text_is_exact() {
        assert_eq!(
            container::ContainerError::RecordCount(1025).to_string(),
            "1025 records; one payload holds at most 1024. Seal the records as two or more payloads (split the input file and run `me seal` on each part)"
        );
    }

    /// T-BYTES of FIX_me_seal_record_cap §4, whole string.
    #[test]
    fn too_large_refusal_text_is_exact() {
        assert_eq!(
            SealError::TooLarge(8280).to_string(),
            "section is 8280 bytes; one payload holds at most 8191 bytes per section. Seal the records as two or more payloads (split the input file and run `me seal` on each part), or pack public md1/mk1 strings unsealed with `me sysw pack`"
        );
    }
}
