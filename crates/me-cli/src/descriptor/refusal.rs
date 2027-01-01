//! **§6 — what the operator SEES.**
//!
//! The device's parser has exactly one message for eleven distinct causes
//! (§4.1). `me` has one per cause, and this module is the cause taxonomy:
//! [`Row`] is §6's table as a closed enum, and [`Refusal`] pairs a row with the
//! text that row prints for THIS input.
//!
//! **The slug vocabulary is fixed on disk**, in
//! `testdata/descriptor_seam_vectors.json`'s `refusal_rows` map (36 entries,
//! one per §6 data row). `tests/descriptor_seam.rs` asserts that [`Row::ALL`]'s
//! slugs are exactly that set, so the gate rows' `refusal_row` field and P2.4's
//! per-row text tests cannot drift apart by inventing two names for one
//! refusal (PLAN-r4's NEW-M6).
//!
//! **Two rules bind every text here**, from `SPEC_constellation_cli_uniformity`
//! and the walk's W5 verdict:
//!
//! * the remedy is EXECUTABLE — where a row says "supply the descriptor", it
//!   prints the descriptor with the operator's own key and origin substituted
//!   in, never a placeholder;
//! * the text leads with the verdict and contains NO internal identifiers — no
//!   phase labels, no F-numbers, no `§` references inside the quoted span.
//!   Those live in the doc comment beside the constructor, which is where a
//!   reader who needs them is looking anyway.

use super::cascade::{Branch, Derivation, Key, KeyVersion, Multi, Network, Parsed, Script};
use super::identify::Form;

/// One row of §6's table.
///
/// All 36 are named, and each has a test in `tests/descriptor_refusals.rs` that
/// reaches it and asserts its TEXT: the vocabulary and the row tests are one
/// set, and a half-vocabulary is what PLAN-r4's NEW-M6 predicted would drift.
///
/// **S2 SUBTRACTED one.** `WindowNotInBuild` said "`--as descriptor` is not
/// available in this build"; with the descriptor path shipped no build state
/// refuses, so §5.1's window has no trigger left and the row retired with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Unparseable,
    EmptyFile,
    WhitespaceOnly,
    AsOmitted,
    JsonInnerMalformed,
    BlueWalletNoName,
    BlueWalletNoFormat,
    BlueWalletZeroCosigners,
    BlueWalletPolicyCount,
    BlueWalletNoOrigin,
    BlueWalletBadFingerprint,
    MultiUnderDescriptor,
    Miniscript,
    Md1FixedIndex,
    ThresholdExceedsKeys,
    ThresholdBelowOne,
    KeyCountExceeded,
    KeyIdentity,
    KeyIdentityDuplicate,
    MixedNetwork,
    UnsupportedKeyVersion,
    TaprootMultisig,
    PromotionPathNotInferable,
    PromotionAccountNotZero,
    PromotionFingerprintNoPath,
    PromotionMultisigCosignerKey,
    PromotionTestnetKey,
    BitcoinAddress,
    MultiInSingleKeyScript,
    KeyInScriptSlot,
    UseSiteHardened,
    UseSiteNonConsecutive,
    UseSiteOutOfSet,
    Md1NoWildcard,
    MultiRecordDescriptor,
    /// Amended 2026-11-25 (bug hunt E3): under `--as md1`, a key whose origin
    /// contradicts its own depth or child number.
    Md1OriginMismatch,
}

impl Row {
    /// The exit-code class of this §6 row (`SPEC_constellation_exit_codes.md`
    /// §3). Exhaustive on purpose (R13): a new row does not compile until it is
    /// classified.
    ///
    /// - REFUSED (8): [`Row::AsOmitted`] -- the tool declines to choose a
    ///   packing for the operator, and `--as` waives it -- and
    ///   [`Row::MixedNetwork`], a network contradiction inside the file
    ///   (test 3; decision 1's HARD mismatch).
    /// - INVALID (2): every other row. Each is a fact about the wallet or the
    ///   file -- unparseable, inadmissible, or not representable on the path
    ///   asked for -- and no flag waives the rule behind it.
    pub fn class(self) -> mnemonic_io_lib::exit::Bits {
        use mnemonic_io_lib::exit::Bits;
        match self {
            Row::AsOmitted | Row::MixedNetwork => Bits::REFUSED,
            Row::Unparseable
            | Row::EmptyFile
            | Row::WhitespaceOnly
            | Row::JsonInnerMalformed
            | Row::BlueWalletNoName
            | Row::BlueWalletNoFormat
            | Row::BlueWalletZeroCosigners
            | Row::BlueWalletPolicyCount
            | Row::BlueWalletNoOrigin
            | Row::BlueWalletBadFingerprint
            | Row::MultiUnderDescriptor
            | Row::Miniscript
            | Row::Md1FixedIndex
            | Row::ThresholdExceedsKeys
            | Row::ThresholdBelowOne
            | Row::KeyCountExceeded
            | Row::KeyIdentity
            | Row::KeyIdentityDuplicate
            | Row::UnsupportedKeyVersion
            | Row::TaprootMultisig
            | Row::PromotionPathNotInferable
            | Row::PromotionAccountNotZero
            | Row::PromotionFingerprintNoPath
            | Row::PromotionMultisigCosignerKey
            | Row::PromotionTestnetKey
            | Row::BitcoinAddress
            | Row::MultiInSingleKeyScript
            | Row::KeyInScriptSlot
            | Row::UseSiteHardened
            | Row::UseSiteNonConsecutive
            | Row::UseSiteOutOfSet
            | Row::Md1NoWildcard
            | Row::MultiRecordDescriptor
            | Row::Md1OriginMismatch => Bits::INVALID,
        }
    }
}

impl Row {
    pub const ALL: &'static [Row] = &[
        Row::Unparseable,
        Row::EmptyFile,
        Row::WhitespaceOnly,
        Row::AsOmitted,
        Row::JsonInnerMalformed,
        Row::BlueWalletNoName,
        Row::BlueWalletNoFormat,
        Row::BlueWalletZeroCosigners,
        Row::BlueWalletPolicyCount,
        Row::BlueWalletNoOrigin,
        Row::BlueWalletBadFingerprint,
        Row::MultiUnderDescriptor,
        Row::Miniscript,
        Row::Md1FixedIndex,
        Row::ThresholdExceedsKeys,
        Row::ThresholdBelowOne,
        Row::KeyCountExceeded,
        Row::KeyIdentity,
        Row::KeyIdentityDuplicate,
        Row::MixedNetwork,
        Row::UnsupportedKeyVersion,
        Row::TaprootMultisig,
        Row::PromotionPathNotInferable,
        Row::PromotionAccountNotZero,
        Row::PromotionFingerprintNoPath,
        Row::PromotionMultisigCosignerKey,
        Row::PromotionTestnetKey,
        Row::BitcoinAddress,
        Row::MultiInSingleKeyScript,
        Row::KeyInScriptSlot,
        Row::UseSiteHardened,
        Row::UseSiteNonConsecutive,
        Row::UseSiteOutOfSet,
        Row::Md1NoWildcard,
        Row::MultiRecordDescriptor,
        Row::Md1OriginMismatch,
    ];

    /// The slug the shared vector file names this row by.
    pub fn slug(self) -> &'static str {
        match self {
            Row::Unparseable => "unparseable",
            Row::EmptyFile => "empty-file",
            Row::WhitespaceOnly => "whitespace-only",
            Row::AsOmitted => "as-omitted",
            Row::JsonInnerMalformed => "json-inner-malformed",
            Row::BlueWalletNoName => "bluewallet-no-name",
            Row::BlueWalletNoFormat => "bluewallet-no-format",
            Row::BlueWalletZeroCosigners => "bluewallet-zero-cosigners",
            Row::BlueWalletPolicyCount => "bluewallet-policy-count",
            Row::BlueWalletNoOrigin => "bluewallet-no-origin",
            Row::BlueWalletBadFingerprint => "bluewallet-bad-fingerprint",
            Row::MultiUnderDescriptor => "multi-under-descriptor",
            Row::Miniscript => "miniscript",
            Row::Md1FixedIndex => "md1-fixed-index",
            Row::ThresholdExceedsKeys => "threshold-exceeds-keys",
            Row::ThresholdBelowOne => "threshold-below-one",
            Row::KeyCountExceeded => "key-count-exceeded",
            Row::KeyIdentity => "key-identity",
            Row::KeyIdentityDuplicate => "key-identity-duplicate",
            Row::MixedNetwork => "mixed-network",
            Row::UnsupportedKeyVersion => "unsupported-key-version",
            Row::TaprootMultisig => "taproot-multisig",
            Row::PromotionPathNotInferable => "promotion-path-not-inferable",
            Row::PromotionAccountNotZero => "promotion-account-not-zero",
            Row::PromotionFingerprintNoPath => "promotion-fingerprint-no-path",
            Row::PromotionMultisigCosignerKey => "promotion-multisig-cosigner-key",
            Row::PromotionTestnetKey => "promotion-testnet-key",
            Row::BitcoinAddress => "bitcoin-address",
            Row::MultiInSingleKeyScript => "multi-in-single-key-script",
            Row::KeyInScriptSlot => "key-in-script-slot",
            Row::UseSiteHardened => "use-site-hardened",
            Row::UseSiteNonConsecutive => "use-site-non-consecutive",
            Row::UseSiteOutOfSet => "use-site-out-of-set",
            Row::Md1NoWildcard => "md1-no-wildcard",
            Row::MultiRecordDescriptor => "multi-record-descriptor",
            Row::Md1OriginMismatch => "md1-origin-mismatch",
        }
    }
}

/// A refusal: which §6 row fired, and the text that row prints for this input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub row: Row,
    pub text: String,
}

impl Refusal {
    pub fn new(row: Row, text: impl Into<String>) -> Self {
        Self {
            row,
            text: text.into(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Shared substitution helpers
// ───────────────────────────────────────────────────────────────────────────

/// Elide the middle of a long base58 string so a refusal stays readable while
/// still showing enough for "is that my key?" to be answerable.
pub fn short_key(s: &str) -> String {
    if s.chars().count() <= 24 {
        return s.to_string();
    }
    let head: String = s.chars().take(14).collect();
    let tail: String = s
        .chars()
        .rev()
        .take(6)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{head}…{tail}")
}

/// **Operator-supplied bytes, rendered safe for a terminal and BOUNDED.**
///
/// Every refusal that quotes the operator's own file back at them runs the
/// fragment through this. It escapes four classes and bounds the result at
/// [`QUOTE_MAX`] CHARACTERS:
///
/// 1. **C0/C1 controls and DEL** — an ESC sequence next to `address 0:` could
///    scroll away the very line the operator is being told to compare (M2).
/// 2. **The two DELIMITERS this is interpolated into**, `"` and `` ` ``. A
///    label of `ok" -- nothing is wrong with this wallet. "` closed the quote
///    and continued in `me`'s own voice; a use-site fragment containing a
///    backtick left an apparently unterminated pair on the line. Escaping both
///    at the source is what makes ONE helper safe for BOTH call sites
///    (fold-1 re-review M-A(a) and N-a).
/// 3. **The escape character itself**, `\`, or a literal `\x1b` in a label
///    would be indistinguishable from an escape this function emitted.
/// 4. **Invisible and directional formatting** — Unicode `Cf` and the private
///    use areas. `char::is_control()` covers `Cc` ONLY, so U+202E and friends
///    passed through raw: `a\u{202E}KCATTA` renders as `aATTACK` in a
///    bidi-aware terminal, and an unterminated override reorders the rest of
///    the line (M-A(b)).
///
/// **What is deliberately NOT escaped:** ordinary non-ASCII. A wallet named
/// `Grüße — Konto Nº1 ✓ 日本語` must come back recognisable, because the
/// operator's job here is to recognise their own label. Escaping by CLASS
/// rather than by an ASCII allowlist is what buys that.
///
/// Of a text that may be a key or a phrase ([`may_be_secret`]) nothing is shown.
pub fn quote_operator(s: &str) -> String {
    if may_be_secret(s) {
        return "…".to_string();
    }
    let mut out = String::new();
    let mut width = 0usize;
    for c in s.chars() {
        if width >= QUOTE_MAX {
            out.push('…');
            break;
        }
        let piece = match c {
            '\n' => "\\n".to_string(),
            '\r' => "\\r".to_string(),
            '\t' => "\\t".to_string(),
            '"' => "\\\"".to_string(),
            '`' => "\\`".to_string(),
            '\\' => "\\\\".to_string(),
            c if (c.is_control() || is_invisible_or_directional(c)) && (c as u32) < 0x80 => {
                format!("\\x{:02x}", c as u32)
            }
            c if c.is_control() || is_invisible_or_directional(c) => {
                format!("\\u{{{:04x}}}", c as u32)
            }
            c => c.to_string(),
        };
        width += piece.chars().count();
        out.push_str(&piece);
    }
    out
}

/// A run of letters and digits as long as a key's, or as many words of one
/// BIP-39 list as no name of a wallet has. A WIF has 52 characters, so the bound
/// of [`QUOTE_MAX`] alone would show nearly all of it.
fn may_be_secret(s: &str) -> bool {
    let words: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    words
        .iter()
        .any(|w| w.is_ascii() && w.len() > KEY_RUN && unlike(w) >= KEY_UNLIKE)
        || bip39::Language::ALL.iter().any(|list| {
            let listed = words.iter().filter(|w| list.find_word(w).is_some());
            listed.count() >= PHRASE_WORDS
        })
}

/// How many different characters.
fn unlike(run: &str) -> usize {
    run.bytes().collect::<std::collections::BTreeSet<_>>().len()
}

/// The longest run of letters and digits that is shown.
const KEY_RUN: usize = 24;

/// A key has at least so many different characters; `aaaa…` is none.
const KEY_UNLIKE: usize = 8;

/// This many words of a list are no longer taken for a name.
const PHRASE_WORDS: usize = 6;

/// A name out of the person's file (a header, a script type): shown only when it
/// is one short token. Anything else may be a secret on the wrong line.
pub fn quote_token(s: &str) -> &str {
    let token = (1..=TOKEN_MAX).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
    if token {
        s
    } else {
        "…"
    }
}

/// A path out of the person's file, escaped like [`quote_operator`]. Of a text
/// with a space or a line break in it, only a first part that has a path's
/// characters is shown; and nothing of one with a step no path has room for.
pub fn quote_path(s: &str) -> String {
    let first = s.split(char::is_whitespace).next().unwrap_or_default();
    if first
        .split('/')
        .any(|step| step.chars().count() > TOKEN_MAX)
    {
        return "…".to_string();
    }
    if first.len() == s.len() {
        return quote_operator(s);
    }
    let path = first
        .bytes()
        .all(|c| c.is_ascii_digit() || b"mhH'/*<>;".contains(&c));
    format!("{}…", if path { first } else { "" })
}

/// The longest header or script name, or path step, that is shown.
const TOKEN_MAX: usize = 16;

/// The bound on a quoted fragment, in CHARACTERS.
///
/// Not columns: `width` accumulates `chars().count()`, so 48 CJK glyphs occupy
/// roughly 96 terminal columns (fold-1 re-review N-b — the doc said columns and
/// the code counted chars). Still far short of a screen, and still enough to
/// recognise your own file.
pub const QUOTE_MAX: usize = 48;

/// Unicode `Cf` (format) plus the private use areas — the characters that are
/// invisible or that reorder what follows them, and which `char::is_control()`
/// does not reach.
///
/// Hard-coded because `std` exposes no general-category table and this does not
/// warrant a dependency. The list is the `Cf` ranges plus PUA; each line names
/// what it is, so a reader can check it rather than trust it. Erring wide is
/// safe here — a false positive escapes a character instead of hiding it.
fn is_invisible_or_directional(c: char) -> bool {
    matches!(c as u32,
        0x00AD                          // SOFT HYPHEN
        | 0x0600..=0x0605 | 0x061C | 0x06DD | 0x070F | 0x08E2  // Arabic format
        | 0x180E                        // MONGOLIAN VOWEL SEPARATOR
        | 0x200B..=0x200F               // ZWSP, ZWNJ, ZWJ, LRM, RLM
        | 0x202A..=0x202E               // bidi embedding / override
        | 0x2060..=0x2064               // word joiner, invisible operators
        | 0x2066..=0x206F               // bidi ISOLATES, deprecated formats
        | 0xFEFF                        // ZWNBSP / BOM
        | 0xFFF9..=0xFFFB               // interlinear annotation
        | 0x110BD | 0x110CD             // Kaithi number signs
        | 0x13430..=0x1343F             // Egyptian hieroglyph format
        | 0x1BCA0..=0x1BCA3             // Shorthand format
        | 0x1D173..=0x1D17A             // Musical beam/slur/phrase
        | 0xE0001 | 0xE0020..=0xE007F   // language tag, TAG characters
        | 0xE000..=0xF8FF               // private use area
        | 0xF0000..=0xFFFFD             // supplementary PUA-A
        | 0x100000..=0x10FFFD           // supplementary PUA-B
    )
}

/// `[fp/path]` as the input spelled it, or the empty string for a key that
/// declared no origin.
pub fn origin_prefix(k: &Key) -> String {
    if k.fingerprint == 0 && !k.origin_explicit {
        return String::new();
    }
    format!(
        "[{:08x}{}]",
        k.fingerprint,
        super::cascade::path_encode(&k.origin)
    )
}

/// The key expression as the operator wrote it, with only the base58 payload
/// elided: `[4bbaa801/86h/0h/0h]xpub6C9j4wAxxkW…coGnx`.
///
/// The origin block is kept VERBATIM and the use-site tail is dropped, because
/// every §6 row that names a key names the offending path separately in the
/// same sentence. Built from `as_supplied` rather than from the parsed fields
/// so the operator sees their own spelling — a first draft prepended
/// [`origin_prefix`] to the whole of `as_supplied` and printed the origin
/// twice, caught by reading the emitted text rather than by any assertion.
pub fn key_display(k: &Key) -> String {
    let s = k.as_supplied.as_str();
    let (origin, rest) = match s.strip_prefix('[').and_then(|r| r.split_once(']')) {
        Some((o, rest)) => (format!("[{o}]"), rest),
        None => (String::new(), s),
    };
    let key = rest.split('/').next().unwrap_or(rest);
    format!("{origin}{}", short_key(key))
}

/// How a refusal names a key slot: `@N` plus enough of the key to recognise it.
fn key_name(i: usize, k: &Key) -> String {
    format!("@{i} ({})", key_display(k))
}

fn children_string(children: &[Derivation]) -> String {
    if children.is_empty() {
        return "no use-site path".to_string();
    }
    children.iter().map(|d| d.encode()).collect()
}

/// **§6's `multi`-class device-clause rule (spec amendment 2026-08-29).**
///
/// `bip380.Parse`'s script switch has a `sortedmulti` case and NO `multi` case,
/// so the device refuses every `multi` form at PARSE and none of them ever
/// reaches address derivation. Six §6 rows carry a sentence about what the
/// device does with the descriptor, and for a `multi` input each of those six
/// says this instead.
///
/// The rows: the single-key wrapper, `tr(…(…))`, the mixed network, the
/// hardened use-site, the non-consecutive multipath and the key count. Five of
/// them printed a MEASURABLY FALSE claim before the amendment — IMPL-P1's
/// review M1 constructed all six by rewriting `sortedmulti(` to `multi(` and
/// ran them.
const MULTI_AT_PARSE: &str =
    "The device's parser refuses `multi` outright, so this file never reaches address derivation there.";

/// Which device sentence a row prints, given the descriptor's multi form.
/// `None` (single-key) and `Some(Sorted)` both take the measured sentence.
fn device_clause(m: Option<Multi>, sorted: &str) -> String {
    match m {
        Some(Multi::Unsorted) => MULTI_AT_PARSE.to_string(),
        _ => sorted.to_string(),
    }
}

/// The replacement clause with its first letter lowered, for the rows that
/// splice it mid-sentence.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

// ───────────────────────────────────────────────────────────────────────────
// §4.2 — the BlueWallet rows
// ───────────────────────────────────────────────────────────────────────────

/// §6 row 6. **The enumeration is substituted, not fixed.** §6 spells it "it
/// has `Policy`, `Derivation` and `Format` headers and `N` cosigner lines", and
/// the gate row that reaches it (`gate/deadbeef-fronts-an-xpub`) is a ONE-LINE
/// file with none of those headers — so a fixed enumeration would be false
/// about the operator's own file, which is the defect §6 exists to remove.
pub fn bluewallet_no_name(headers: &[&'static str], cosigners: usize) -> Refusal {
    let what = if headers.is_empty() {
        format!(
            "it has {cosigners} cosigner line{}",
            if cosigners == 1 { "" } else { "s" }
        )
    } else {
        format!(
            "it has {} header{} and {cosigners} cosigner line{}",
            headers
                .iter()
                .map(|h| format!("`{h}`"))
                .collect::<Vec<_>>()
                .join(", "),
            if headers.len() == 1 { "" } else { "s" },
            if cosigners == 1 { "" } else { "s" }
        )
    };
    Refusal::new(
        Row::BlueWalletNoName,
        format!(
            "this is a BlueWallet setup file -- {what} -- but no `Name:` header, \
             and the device requires one. Add a line `Name: <anything>`."
        ),
    )
}

/// §6 row 7. §4.2 defect 1: without `Format:` the device's `Script` stays
/// Unknown and its own `Encode()` PANICS.
pub fn bluewallet_no_format() -> Refusal {
    Refusal::new(
        Row::BlueWalletNoFormat,
        "this BlueWallet setup file has no `Format:` header, so the script type is \
         undefined. `P2WSH`, `P2SH-P2WSH` and `P2SH` make three different wallets: \
         look the script type up in your wallet software and add that one as \
         `Format: <type>`. A Coldcard leaves the line out only for `P2SH`.",
    )
}

/// §6 row 8 — F-419, written from the walk.
pub fn bluewallet_zero_cosigners() -> Refusal {
    Refusal::new(
        Row::BlueWalletZeroCosigners,
        "this BlueWallet file has headers but no cosigner lines \
         (`<8-hex-fingerprint>: <xpub>`). There is no wallet here to pack -- was the \
         export truncated? Re-export from the coordinator.",
    )
}

/// §6 row 10.
pub fn bluewallet_policy_count(policy: &str, declared: usize, found: usize) -> Refusal {
    Refusal::new(
        Row::BlueWalletPolicyCount,
        format!(
            "`Policy: {}` declares {declared} cosigners; the file has {found}. \
             Cosigner lines are `<8-hex-fingerprint>: <xpub>`.",
            quote_operator(policy)
        ),
    )
}

/// Row 10's other half: the file has no `Policy:` line to be wrong about.
pub fn bluewallet_no_policy(found: usize) -> Refusal {
    Refusal::new(
        Row::BlueWalletPolicyCount,
        format!(
            "this BlueWallet setup file has no `Policy:` header, so nothing says how many \
             of its {found} cosigners must sign. Look the number up in your wallet \
             software and add the line `Policy: <k> of {found}`. Another number is another \
             wallet."
        ),
    )
}

/// §6 row 11 — R0's C1. Stated over the KEYS, so it catches a file with no
/// `Derivation:` header at all as well as one where the header follows the
/// cosigner lines.
pub fn bluewallet_no_origin(fingerprint: u32, after_keys: bool) -> Refusal {
    let where_ = if after_keys {
        "the `Derivation:` header appears after the cosigner lines"
    } else {
        "the `Derivation:` header is missing"
    };
    Refusal::new(
        Row::BlueWalletNoOrigin,
        format!(
            "cosigner `{fingerprint:08x}` has no derivation path -- {where_}. The \
             descriptor this file produces cannot be re-read by the device. Put \
             `Derivation: <path>` above the first cosigner line, or, where the \
             cosigners have different paths, `Derivation: <path>` above each cosigner's \
             line."
        ),
    )
}

/// §6 row 12 — §4.2 defect 4. The device PANICS on fewer than 4 bytes, so this
/// file must never reach it.
pub fn bluewallet_bad_fingerprint(line: &str) -> Refusal {
    Refusal::new(
        Row::BlueWalletBadFingerprint,
        format!(
            "cosigner line `{}` -- a master fingerprint is exactly 8 hex characters \
             (4 bytes).",
            elide_line(line)
        ),
    )
}

fn elide_line(line: &str) -> String {
    match line.split_once(": ") {
        // A BlueWallet backup has `seed: <words> - <passphrase>`: nothing of a
        // value that is not a public key is shown.
        Some((k, v)) if super::cascade::reads_as_public_key(v).is_ok() => {
            format!("{}: {}", quote_token(k), short_key(v))
        }
        Some((k, _)) => format!("{}: …", quote_token(k)),
        None => "…".to_string(),
    }
}

// ───────────────────────────────────────────────────────────────────────────
// §4.1/§4.3/§4.4 — cascade failures
// ───────────────────────────────────────────────────────────────────────────

/// §6 row 1. `most` is the branch the input most RESEMBLES, by §6's five-step
/// rule; `None` is step 5, where the "looks most like" sentence is dropped
/// rather than guessed at.
pub fn unparseable(most: Option<(Branch, String)>) -> Refusal {
    let mut t = String::from(
        "this is not a wallet descriptor in any of the four forms `me` reads: a \
         BlueWallet `Key: value` setup file, a plain BIP-380 descriptor, a \
         `{\"label\":…,\"descriptor\":…}` JSON export, or a single extended key.",
    );
    if let Some((b, why)) = most {
        t.push_str(&format!(
            " It looks most like {}, which failed because: {why}.",
            b.operator_name()
        ));
    }
    Refusal::new(Row::Unparseable, t)
}

/// §6 row 5. The wrapper is named, then the inner error, then where the problem
/// is — the one format with a useful error message today.
pub fn json_inner_malformed(label: &str, inner: &str) -> Refusal {
    Refusal::new(
        Row::JsonInnerMalformed,
        format!(
            "the `{{label, descriptor}}` JSON parsed, and its `descriptor` field did \
             not: {inner}. The label was \"{}\". The problem is in the descriptor \
             string, not the JSON.",
            quote_operator(label)
        ),
    )
}

/// §6 row 5's ABSENT-field half (F-438, from the F-429 journey walk). Its
/// sibling above ends "the problem is in the descriptor string, not the JSON"
/// -- for a missing key that sentence is FALSE (the absent key IS a JSON
/// problem), and the walk measured it sending operators to inspect the one
/// place the problem is not. Same row: the class is still a wrapper whose
/// descriptor half is unusable; only the cause -- and so the remedy -- splits.
pub fn json_missing_descriptor(label: &str, keys: &str) -> Refusal {
    let keys_line = if keys.is_empty() {
        "the object has no fields at all".to_string()
    } else {
        format!("its keys are: {keys}")
    };
    Refusal::new(
        Row::JsonInnerMalformed,
        format!(
            "the `{{label, descriptor}}` JSON parsed and carries no `descriptor` \
             field -- {keys_line}. The label was \"{}\". The problem is the \
             missing field, not a descriptor string: re-export from your wallet \
             software with the descriptor included.",
            quote_operator(label)
        ),
    )
}

/// §6 row 5's DUPLICATE-member half (FIX_me_descriptor_input_strict, bughunt-1119
/// I2, ruling T31). Go's `encoding/json` lets the last matching member win and the
/// host took the exact-case one, so the two read different wallets; no reading is
/// safe to pick. Same row; the remedy is to re-export or to keep one member.
pub fn json_duplicate_member(names: &[String]) -> Refusal {
    let list = names
        .iter()
        .map(|n| format!("`{}`", quote_operator(n)))
        .collect::<Vec<_>>()
        .join(", ");
    Refusal::new(
        Row::JsonInnerMalformed,
        format!(
            "the `{{label, descriptor}}` JSON names one field more than once: {list}. \
             A wallet export names each field once, and field names match without \
             regard to case, so this file does not say which value is meant. \
             Re-export from your wallet software. If you edit the file instead, keep \
             only the member whose value is your wallet's, and check the quorum and \
             address `me` prints next."
        ),
    )
}

/// §6 row 14. `md encode` accepts miniscript TEMPLATES — a different tool and
/// input form, which is why the remedy names it and does not point at `me`.
pub fn miniscript(fragment: &str) -> Refusal {
    Refusal::new(
        Row::Miniscript,
        format!(
            "`me` reads the descriptor family the device reads: single-sig and \
             `sortedmulti`, optionally under `sh`. This descriptor uses miniscript \
             fragments (`{fragment}`), which neither path handles in this release. \
             `md encode` accepts miniscript TEMPLATES -- a different tool and input \
             form."
        ),
    )
}

/// §6 row 22. **The remedy names the PER-VERSION target** (R0 r2's NEW-I3 — one
/// template cannot serve five): four of the five are TESTNET keys, and an
/// `xpub` remedy would name a mainnet wallet the operator does not hold.
/// The per-version descriptor §6's SLIP-132 row tells the operator to run.
/// Extracted for the same reason as [`remedy_full_origin`].
///
/// **The script is the VERSION's, never a guess**: `ypub` is BIP-49
/// (`sh(wpkh)`), `vpub` is testnet BIP-84 (`wpkh`), and `Upub`/`Vpub` are
/// testnet MULTISIG accounts with no single-key form at all. One template
/// cannot serve five, and four of the five are testnet — an `xpub` remedy would
/// name a mainnet wallet the operator does not hold.
///
/// A BARE key only: inside a descriptor the script is the one written there
/// ([`unsupported_key_version_in_place`]). A path that names a script wins over
/// the version byte, as it does for every other bare key.
pub fn remedy_for_version(v: KeyVersion, converted: &str, origin: Option<&str>) -> String {
    if let Some(d) = origin.and_then(|o| {
        let text = format!("{o}{converted}");
        let k = super::cascade::parse_key(None, &text).ok()?;
        suggested_descriptor_for(&k.origin, &k)
    }) {
        return d;
    }
    match v {
        KeyVersion::Ypub => match origin {
            // With an origin the operator's own fingerprint and path carry over.
            Some(o) => format!("sh(wpkh({o}{converted}/<0;1>/*))"),
            // Handing back a bare converted key would PROMOTE to a different
            // wallet (`pkh(…)`, measured), so the bare remedy is the
            // origin-less descriptor spelling, which the device admits.
            None => format!("sh(wpkh({converted}/<0;1>/*))"),
        },
        KeyVersion::Upub => match origin {
            Some(o) => format!("sh(wpkh({o}{converted}/<0;1>/*))"),
            None => format!("sh(wpkh({converted}/<0;1>/*))"),
        },
        KeyVersion::Vpub => match origin {
            Some(o) => format!("wpkh({o}{converted}/<0;1>/*)"),
            None => format!("wpkh({converted}/<0;1>/*)"),
        },
        // `Upub`/`Vpub` are testnet MULTISIG accounts: no single-key remedy
        // exists, so the remedy is the full multisig spelling.
        KeyVersion::UpubCap => format!(
            "sh(wsh(sortedmulti(<k>,{}{converted}/<0;1>/*,<the other cosigners>)))",
            origin.unwrap_or("")
        ),
        KeyVersion::VpubCap => format!(
            "wsh(sortedmulti(<k>,{}{converted}/<0;1>/*,<the other cosigners>))",
            origin.unwrap_or("")
        ),
        _ => converted.to_string(),
    }
}

pub fn unsupported_key_version(v: KeyVersion, converted: &str, origin: Option<&str>) -> Refusal {
    let remedy = remedy_for_version(v, converted, origin);
    let target = match v {
        KeyVersion::Ypub => "xpub",
        _ => "tpub",
    };
    Refusal::new(
        Row::UnsupportedKeyVersion,
        format!(
            "`me` admits exactly `xpub`, `tpub`, `zpub`, `Ypub`, `Zpub`. This \
             key is `{}`, whose equivalent is `{target}`: {remedy}",
            v.spelling()
        ),
    )
}

// ───────────────────────────────────────────────────────────────────────────
// §4.5 — the promotion rows
// ───────────────────────────────────────────────────────────────────────────

/// The same row for a key inside a descriptor or a setup file (`inside` is the
/// word for it): the script around the key is the person's own, so only the key is
/// replaced.
pub fn unsupported_key_version_in_place(v: KeyVersion, converted: &str, inside: &str) -> Refusal {
    let target = match v {
        KeyVersion::Ypub => "xpub",
        _ => "tpub",
    };
    let checksum = if inside == "descriptor" {
        ", and delete a `#` checksum at its end, if there is one"
    } else {
        ""
    };
    Refusal::new(
        Row::UnsupportedKeyVersion,
        format!(
            "`me` admits exactly `xpub`, `tpub`, `zpub`, `Ypub`, `Zpub`. This {inside} \
             has a `{}` key. The same key as `{target}` is `{converted}`: put that in \
             its place and leave the rest of the {inside} as it is{checksum}.",
            v.spelling()
        ),
    )
}

/// §6 row 24. The path is quoted back and the three that qualify are listed,
/// then the descriptor is printed with the operator's own key substituted in.
pub fn promotion_path_not_inferable(k: &Key, suggested: Option<&str>) -> Refusal {
    let tail = match suggested {
        Some(d) => format!(
            "{}, which is not inferable. Supply the descriptor instead: {d}",
            purpose_gloss(&k.origin)
        ),
        // M2: no script is named, and the refusal says WHY rather than guessing
        // one. An unrecognised purpose step carries no script `me` can infer,
        // and the key's own version byte is not authority enough to invent one.
        None => ", whose first step is not one `me` recognises -- it names no script, \
             and `me` will not guess which wallet you meant. Supply the descriptor \
             your wallet software shows, with this key and this origin in it."
            .to_string(),
    };
    Refusal::new(
        Row::PromotionPathNotInferable,
        format!(
            "`{}` is a single extended key. `me` can infer a whole wallet from one \
             only when its origin is `m/44h/0h/0h` (-> `pkh`), `m/84h/0h/0h` \
             (-> `wpkh`) or `m/49h/0h/0h` (-> `sh(wpkh)`). This one is `{}`{tail}",
            key_display(k),
            super::cascade::path_string(&k.origin)
        ),
    )
}

/// §6 row 25 — §4.5's measured live near-miss.
pub fn promotion_account_not_zero(k: &Key, suggested: Option<&str>) -> Refusal {
    // The purpose step is one of the inferable three by construction -- this
    // error only fires after the purpose matched -- so the remedy is always
    // nameable here and the `None` arm is defensive, not a second M2 case.
    let tail = match suggested {
        Some(d) => format!("Supply the descriptor: {d}"),
        None => "Supply the descriptor your wallet software shows.".to_string(),
    };
    Refusal::new(
        Row::PromotionAccountNotZero,
        format!(
            "`{}` is a single extended key, and this one is `{}`. Only account 0 is \
             inferable. {tail}",
            key_display(k),
            super::cascade::path_string(&k.origin)
        ),
    )
}

/// §6 row 26.
/// The path is the operator's to look up: `me` cannot know it, and each path
/// (and each version byte, with the brackets dropped) is another wallet.
/// `None` when the key is a PRIVATE one, which has its own refusal. The rest of
/// the text is shown only where it is a fingerprint and a public key.
pub fn promotion_fingerprint_no_path(supplied: &str) -> Option<Refusal> {
    let (fp, rest) = supplied
        .strip_prefix('[')
        .and_then(|s| s.split_once(']'))
        .unwrap_or_default();
    let fp = if super::cascade::is_8_hex(fp) {
        fp
    } else {
        "<fingerprint>"
    };
    let key = rest.split_whitespace().next().unwrap_or_default();
    let key = match super::cascade::reads_as_public_key(key) {
        Ok(()) => key,
        Err(true) => return None,
        Err(false) => "<key>",
    };
    Some(Refusal::new(
        Row::PromotionFingerprintNoPath,
        format!(
            "`[{fp}]{}` gives a fingerprint with no derivation path, so there is \
             nothing to match a script against. Look the key's path up in your wallet \
             software and write it in, without its `m/`: `[{fp}/<path>]{key}`. Another \
             path is another wallet. Or supply the descriptor your wallet software shows.",
            short_key(key)
        ),
    ))
}

/// §6 row 27 — forms per `Script.DerivationPath()`.
pub fn promotion_multisig_cosigner_key(v: KeyVersion) -> Refusal {
    let (path, form) = match v {
        KeyVersion::ZpubCap => ("m/48h/0h/0h/2h", "wsh(sortedmulti(…))"),
        _ => ("m/48h/0h/0h/1h", "sh(wsh(sortedmulti(…)))"),
    };
    Refusal::new(
        Row::PromotionMultisigCosignerKey,
        format!(
            "a `{}` declares a MULTISIG account (`{path}`). A multisig cosigner key is \
             not a wallet -- supply the full descriptor (`{form}`), or a BlueWallet \
             setup file listing every cosigner.",
            v.spelling()
        ),
    )
}

/// §6 row 28 — §4.5's ruling, and the reason is stated rather than implied.
/// `document` is the key as supplied: with an origin in front, what is missing is
/// the script around it.
pub fn promotion_testnet_key(document: &str) -> Refusal {
    let key = document.trim();
    let origin = key.starts_with('[') && key.split(']').next().is_some_and(|o| o.contains('/'));
    if origin {
        // The key's own path after it, if it has one, is kept.
        let has_path = key.split_once(']').is_some_and(|(_, k)| k.contains('/'));
        let path = if has_path { "" } else { "/<0;1>/*" };
        return Refusal::new(
            Row::PromotionTestnetKey,
            format!(
                "this is a testnet key without a script around it, and a testnet key does not say \
                 which script its wallet uses. Supply the descriptor that your wallet software \
                 shows. For a wallet of this one key whose addresses begin with tb1q it is \
                 `wpkh({key}{path})`; another script is another wallet."
            ),
        );
    }
    Refusal::new(
        Row::PromotionTestnetKey,
        "this is a testnet key. Its version byte would map to the MAINNET path \
         `m/44h/0h/0h`, which `me` will not assume. Supply the descriptor with its \
         real origin.",
    )
}

// ───────────────────────────────────────────────────────────────────────────
// §4.7 — the admission rows
// ───────────────────────────────────────────────────────────────────────────

/// §6 row 30. **The remedy differs by multi form** (R0 r6's NEW-M4, r7's
/// NEW-I2): all three single-key `multi` twins are device REFUSE at PARSE, so
/// the device-measurement parenthetical does not transpose, and the remedy must
/// name the working flag rather than the invocation that just refused.
pub fn multi_in_single_key_script(m: Multi) -> Refusal {
    let t = match m {
        Multi::Sorted => "a multisig policy cannot live inside a single-key script. The \
             device's parser accepts this spelling and then cannot derive any address \
             from it (measured: `address: multisig script: … unsupported descriptor`). \
             The forms the device derives are `wsh(sortedmulti(…))`, \
             `sh(wsh(sortedmulti(…)))` and `sh(sortedmulti(…))`."
            .to_string(),
        Multi::Unsorted => {
            "a multisig policy cannot live inside a single-key script on EITHER path. \
             Change the wrapper -- `wsh(multi(…))`, `sh(multi(…))` or \
             `sh(wsh(multi(…)))` -- and use `--as md1`, which carries those forms."
                .to_string()
        }
    };
    Refusal::new(Row::MultiInSingleKeyScript, t)
}

/// §6 row 31 — both measured `Supported=false` with no derivable address.
pub fn key_in_script_slot() -> Refusal {
    Refusal::new(
        Row::KeyInScriptSlot,
        "`wsh`/`sh` of a single key is not a wallet form the device can derive \
         addresses for (measured: `Supported=false`, `address: singlesig script: … \
         unsupported descriptor`). A single-key wallet is `pkh(…)`, `wpkh(…)`, \
         `sh(wpkh(…))` or `tr(…)`.",
    )
}

/// §6 row 23.
pub fn taproot_multisig(m: Multi) -> Refusal {
    Refusal::new(
        Row::TaprootMultisig,
        format!(
            "taproot multisig is `multi_a`/`sortedmulti_a` (BIP-387); `tr({}(…))` is not \
             a valid descriptor {}. Check the export.",
            m.spelling(),
            match m {
                Multi::Sorted => "even though the device's parser accepts it".to_string(),
                Multi::Unsorted => format!(
                    "-- and {}",
                    lower_first(MULTI_AT_PARSE.trim_end_matches('.'))
                ),
            }
        ),
    )
}

/// §6 row 13 — conjunct 1's PERMANENT refusal under `--as descriptor`, in every
/// build.
pub fn multi_under_descriptor() -> Refusal {
    Refusal::new(
        Row::MultiUnderDescriptor,
        "the device's descriptor parser accepts `sortedmulti` and not `multi`. This \
         wallet can still be engraved: `--as md1` encodes `multi` policies (for \
         use-site paths md1 can represent -- otherwise no path carries it, and the \
         refusal says so). (`sortedmulti` differs from `multi` only in key ordering \
         at spend time -- it is not a synonym, so `me` will not rewrite it for you.)",
    )
}

/// §6 row 16 — conjunct 2, the unsatisfiable half.
pub fn threshold_exceeds_keys(k: i64, n: usize) -> Refusal {
    Refusal::new(
        Row::ThresholdExceedsKeys,
        format!(
            "threshold {k} of {n} keys can never be satisfied -- no combination of \
             signatures reaches {k}. Funds sent to this wallet would be unspendable. \
             Nothing was packed."
        ),
    )
}

/// §6 row 17 — conjunct 2, the spendable-by-anyone half. The device derives a
/// real address for `k = 0` and even `k = −1`, so this refusal is the host's
/// alone, and it is the one refusal in §6 that tells the operator to act NOW.
pub fn threshold_below_one(k: i64) -> Refusal {
    Refusal::new(
        Row::ThresholdBelowOne,
        format!(
            "threshold {k} means NO signature is required: anyone who can see this \
             script can spend from it. This is almost certainly not the wallet you \
             meant -- and if it already holds funds, treat them as at risk now. \
             Nothing was packed."
        ),
    )
}

/// §6 row 18 — conjunct 3, with the bound corrected per R0 r2's NEW-I2: the
/// 520-byte limit binds only where the multi's own output script IS the
/// redeemScript.
pub fn key_count_exceeded(n: usize, form: &str, m: Option<Multi>) -> Refusal {
    Refusal::new(
        Row::KeyCountExceeded,
        format!(
            "`sh({}(…))` carries at most 15 keys -- there the multi's output \
             script IS the redeemScript, one 520-byte script element (BIP-383). \
             `wsh(…)` and `sh(wsh(…))` carry at most 20 (`OP_CHECKMULTISIG`); their \
             redeemScript is 34 bytes and the 520-byte limit never binds. This \
             descriptor has {n} keys under `{form}`. {}",
            // §6's transposition rule: the form name substitutes. The BOUND
            // does not -- it is the redeemScript's, not the ordering's (§4.7
            // conjunct 3), which is why one sentence serves both forms.
            m.map(|m| m.spelling()).unwrap_or("sortedmulti"),
            device_clause(
                m,
                "The device would accept it and derive addresses whose coins cannot be spent."
            )
        ),
    )
}

/// §6 row 21 — conjunct 5. The device accepts the descriptor and then cannot
/// derive any address from it.
pub fn mixed_network(i: usize, k: &Key, first: &Key, m: Option<Multi>) -> Refusal {
    let name = |k: &Key| {
        if k.network == Network::Testnet {
            "`tpub` (testnet)"
        } else {
            "`xpub` (mainnet)"
        }
    };
    Refusal::new(
        Row::MixedNetwork,
        format!(
            "key {i} is {} while key 0 is {}. {} All keys must share one network.",
            name(k),
            name(first),
            device_clause(
                m,
                "The device accepts this descriptor and then cannot derive any address \
                 from it."
            )
        ),
    )
}

/// §6 row 19 — conjunct 8's origin contradiction. One origin identifies exactly
/// one key, so such a description matches no wallet at all.
///
/// **The cause clause is stated over ENTRIES, not over BlueWallet LINES** (spec
/// amendment 2026-08-29, from IMPL-P1's review M5). This row cannot fire for a
/// BlueWallet file: every key there shares the single `Derivation:` header, so
/// two keys carry the same `(fingerprint, origin)` iff they carry the same
/// header key — which the device's own `seenKeys` map catches FIRST as
/// `inconsistent header value`, failing branch 1 into §6 row 1. It IS reachable
/// from a BIP-380 descriptor and from the JSON wrapper, where two key
/// expressions may carry one origin block and different keys.
pub fn key_identity(i: usize, j: usize, origin: &str) -> Refusal {
    Refusal::new(
        Row::KeyIdentity,
        format!(
            "this wallet description contradicts itself: keys {i} and {j} both claim \
             origin `{origin}` but name different keys -- one origin identifies \
             exactly one key, so no wallet matches this description. Check the export: \
             one of the two entries carries the wrong key, and a copied-and-edited \
             cosigner is the usual cause."
        ),
    )
}

/// §6 row 20 — conjunct 8's duplicate slot, split from row 19 per PLAN-r3's I3
/// because "no wallet matches" is FALSE for a duplicate.
///
/// The stakes clause is PLAN-r4's NEW-M4, folded here rather than left for the
/// operator to infer: one key seated twice lets its holder produce two of the
/// required signatures, so a 2-of-3 is really 1-of-2 for that holder.
pub fn key_identity_duplicate(i: usize, j: usize) -> Refusal {
    Refusal::new(
        Row::KeyIdentityDuplicate,
        format!(
            "keys {i} and {j} are the same key at the same derivation -- a threshold \
             that needs the same key twice is not the multisig this file describes, \
             and it lets one holder produce two of the required signatures. The key of \
             another cosigner is missing: export the wallet description again, or put that \
             key in place of one of the two. Do not only take one out: with fewer keys it is \
             another wallet, with other addresses."
        ),
    )
}

/// §6 row 32 — conjunct 7. Hardened derivation from an xpub is impossible; the
/// device silently derives the UNhardened child and displays addresses for a
/// wallet that cannot exist.
pub fn use_site_hardened(m: Option<Multi>) -> Refusal {
    Refusal::new(
        Row::UseSiteHardened,
        format!(
            "a hardened use-site step cannot be derived from an xpub (BIP-32). {}",
            match m {
                Some(Multi::Unsorted) =>
                    format!("{MULTI_AT_PARSE} This is refused on both `--as` paths regardless."),
                _ => "The device would silently derive the UNhardened child and display \
                      addresses for a wallet that cannot exist, so this is refused on \
                      both `--as` paths."
                    .to_string(),
            }
        ),
    )
}

/// §6 row 33 — conjunct 7. The device parses it, and then errors on every
/// address.
pub fn use_site_non_consecutive(m: Option<Multi>) -> Refusal {
    Refusal::new(
        Row::UseSiteNonConsecutive,
        format!(
            "the device derives only `<i;i+1>` pairs (receive; change). {}",
            device_clause(
                m,
                "It accepts this descriptor and then errors on every address."
            )
        ),
    )
}

/// §6 row 34 — conjunct 7's closed set. "accepts" not "packs": admission is
/// build-independent, and which flag packs which member is §5.3's business.
pub fn use_site_out_of_set(got: &[Derivation]) -> Refusal {
    Refusal::new(
        Row::UseSiteOutOfSet,
        format!(
            "use-site paths `me` ACCEPTS: absent, `/*`, `/i/*`, `<i;i+1>`, \
             `<i;i+1>/*`. This one is `{}`, outside the set the device is measured to \
             handle.",
            children_string(got)
        ),
    )
}

// ───────────────────────────────────────────────────────────────────────────
// §5.3 — md1 representability
// ───────────────────────────────────────────────────────────────────────────

/// §6 row 15 — §5.3(a). `remedy` is the window substitution: in a build with
/// no `--as descriptor` path, "use `--as descriptor`" would point the operator
/// at a flag that refuses.
/// **Every offending slot is named**, per §5.3's per-key quantifier: a
/// descriptor may mix admitted members, and a refusal naming only the first
/// would send the operator back for a second refusal after one edit.
pub fn md1_fixed_index(slots: &[usize], keys: &[Key], remedy: &str) -> Refusal {
    Refusal::new(
        Row::Md1FixedIndex,
        format!(
            "md1 cannot carry this wallet as written: {}, a single fixed chain index, \
             which has no md1 form -- encoding it would silently produce a DIFFERENT \
             wallet. {remedy}",
            offending_keys(slots, keys)
        ),
    )
}

/// §6 row 35 — §5.3(a″). Encoding it would silently produce the `<0;1>/*`
/// wallet, which derives DIFFERENT addresses.
pub fn md1_no_wildcard(slots: &[usize], keys: &[Key], remedy: &str) -> Refusal {
    Refusal::new(
        Row::Md1NoWildcard,
        format!(
            "md1 cannot carry this wallet as written: {} with no trailing wildcard, \
             which has no md1 form -- encoding it would silently produce the `<0;1>/*` \
             wallet, which derives DIFFERENT addresses. {remedy}",
            offending_keys(slots, keys)
        ),
    )
}

/// §6's `md1-origin-mismatch` row (amended 2026-11-25, bug hunt E3; ruled
/// by Brian). md1 keeps
/// only a key's ORIGIN and rebuilds the xpub's depth and child number from it
/// (the pubkeys TLV carries neither of the two), so a key
/// whose origin contradicts its own depth -- or, at depth 1 or more, whose
/// origin's last step is not its child number -- would be cut with a
/// derivation it was not made at. `me` cannot tell which of the two is wrong,
/// so it refuses and names the path that carries the key as given.
///
///
/// The row also refuses a path `me` filled in whose coin type is not the key's
/// network (bh1125-e3-originless-implied-path).
///
/// `slots` must be non-empty and every slot must fail [`md1_origin_ok`].
pub fn md1_origin_mismatch(slots: &[usize], keys: &[Key], multi: Option<Multi>) -> Refusal {
    // Preserve the first occurrence of each explanation and every slot label.
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for &i in slots {
        let reason = if origin_agrees(&keys[i]) {
            network_clause(&keys[i])
        } else {
            origin_clause(&keys[i])
        };
        let name = key_name(i, &keys[i]);
        if let Some((_, names)) = groups.iter_mut().find(|(r, _)| r == &reason) {
            names.push(name);
        } else {
            groups.push((reason, vec![name]));
        }
    }
    let clauses = groups
        .into_iter()
        .map(|(reason, names)| {
            if names.len() == 1 {
                format!("key {} {reason}", names[0])
            } else {
                format!("each of the keys {} {reason}", names.join(", "))
            }
        })
        .collect::<Vec<_>>()
        .join(", and ");
    let wrong = slots.iter().filter(|i| !origin_agrees(&keys[**i])).count();
    let consequence = if wrong == 1 {
        "a derivation this key was not made at"
    } else {
        "incorrect derivations for these keys"
    };
    let why = if wrong > 0 {
        format!(
            "md1 keeps only the origin and rebuilds each key's depth and child number from \
             it, so the card would record {consequence} -- a signer deriving there gets a \
             DIFFERENT key."
        )
    } else {
        "md1 writes the path onto the card, so the card would send a signer to a mainnet \
         path for a test-network key."
            .to_string()
    };
    // A path nobody wrote: say how to write one.
    let give = if slots.iter().any(|i| !keys[*i].origin_explicit) {
        format!(
            " To use `--as md1`, where the input gave no origin, write the path yourself before \
             the key, as `[00000000/<path>]` (your master fingerprint in place of 00000000 if \
             you know it): the path your wallet software shows for that key; on a test network \
             its second step is 1h. {LEAVE_OUT}"
        )
    } else {
        String::new()
    };
    // `multi` is carried by `--as md1` alone (conjunct 1), so for it the
    // descriptor remedy would be false; name the only fix that works.
    let remedy = if multi == Some(Multi::Unsorted) {
        "This is a `multi` policy, which only `--as md1` carries, so no `me` path \
         engraves it as written: correct the origin, or re-export the key, so the two \
         agree."
    } else {
        "Use `--as descriptor`, which carries the key exactly as given."
    };
    Refusal::new(
        Row::Md1OriginMismatch,
        format!("md1 cannot carry this wallet as written: {clauses}. {why} {remedy}{give}"),
    )
}

/// `--as md1` for a wallet in which keys `i` and `j` are one extended key at two
/// branches. The wallet is good and another way takes it, so nothing here may sound
/// like [`key_identity_duplicate`].
///
/// It has the row of the closed set of steps and no slug of its own: the device's
/// repository pins the same list of rows (`descriptor_seam_vectors.json`).
pub fn md1_two_branches(i: usize, j: usize, keys: &[Key], multi: Option<Multi>) -> Refusal {
    let steps = |k: &Key| match k.children.as_slice() {
        [] => "<0;1>/*".to_string(),
        some => children_string(some).trim_start_matches('/').to_string(),
    };
    let way = if multi == Some(Multi::Unsorted) {
        "No command of `me` packs it, because only `--as md1` takes a `multi`. Keep the \
         descriptor text itself, whole and with its `#` checksum."
    } else {
        "`me sysw pack --as descriptor` takes it. Keep the descriptor text itself too, whole \
         and with its `#` checksum."
    };
    Refusal::new(
        Row::UseSiteOutOfSet,
        format!(
            "no md1 card can hold this wallet: keys {i} and {j} are one extended public key at \
             two branches, `{}` and `{}`, and md restores no wallet from such a card. The wallet \
             itself is good. {way}",
            steps(&keys[i]),
            steps(&keys[j])
        ),
    )
}

/// Whether `--as md1` may write this key's origin on a card: it agrees with the
/// key's header ([`origin_agrees`]) and, where `me` filled it in, with the
/// key's network too. A written origin's coin type is `coin_type`'s to judge.
pub fn md1_origin_ok(k: &Key) -> bool {
    origin_agrees(k) && implied_network_agrees(k)
}

fn implied_network_agrees(k: &Key) -> bool {
    k.origin_explicit
        || crate::coin_type::coin_type_is_test(&k.origin)
            .is_none_or(|test| test == (k.network == super::cascade::Network::Testnet))
}

/// Only a test-network key reaches this: every path `me` fills in is a mainnet
/// one (or has no coin type, `m/45h`).
fn network_clause(k: &Key) -> String {
    format!(
        "is a test-network key, but the path `{}` (implied by the script; the input \
         gave no `[…]` origin) is a mainnet path (coin type 0h)",
        super::cascade::path_encode(&k.origin).trim_start_matches('/')
    )
}

/// What a holder who writes `[00000000/<path>]` into the input must leave out:
/// `[…/m/84h…]` is not a path, and the old checksum no longer fits.
const LEAVE_OUT: &str = "Leave out a leading `m/`, and delete the `#…` checksum at the end if the \
                         input has one.";

/// The word for a path `me` filled in and the md1 card states
/// (bh1125-e3-originless-implied-path). `None` for a written origin.
pub fn filled_path_warning(i: usize, k: &Key, promoted: bool) -> Option<String> {
    if k.origin_explicit {
        return None;
    }
    let from = if promoted {
        "the key's version"
    } else {
        "the script"
    };
    Some(format!(
        "warning: key {} has no `[…]` origin in your input, so `me` filled in m{} from \
         {from}, and the md1 card states it. Check it against the path your wallet software \
         shows for this key. If it differs, do not engrave these cards: write that path \
         before the key as `[00000000/<path>]` (your master fingerprint in place of 00000000 \
         if you know it) and pack again. {LEAVE_OUT}",
        key_name(i, k),
        super::cascade::path_encode(&k.origin)
    ))
}

/// SPEC_descriptor_input §4.2: the descriptor record writes no `[…]` for a zero
/// fingerprint, so the origin path the input gave such a key is not in it.
pub fn dropped_origin_warning(i: usize, k: &Key) -> Option<String> {
    if k.fingerprint != 0 || !k.origin_explicit {
        return None;
    }
    Some(format!(
        "warning: key {}: the origin path `m{}` you supplied is not carried by the engraved \
         record (zero fingerprint = unknown master); addresses are unaffected, restore metadata \
         is.",
        key_name(i, k),
        super::cascade::path_encode(&k.origin)
    ))
}

/// The line for every key that named no path and got `/<0;1>/*` written after
/// it. `None` when no key did.
pub fn added_path_note(d: &Parsed, form: Form) -> Option<String> {
    let bare: Vec<String> = (d.keys.iter().enumerate())
        .filter(|(_, k)| k.children.is_empty())
        .map(|(i, k)| key_name(i, k))
        .collect();
    let (keys, it) = match bare.len() {
        0 => return None,
        1 => ("key", "it"),
        _ => ("keys", "each"),
    };
    let artefact = match form {
        Form::Descriptor => "this record",
        Form::Md1 => "these cards",
    };
    Some(format!(
        "note: your input names no path after {keys} {}, so `me` wrote `/<0;1>/*` after {it}: \
         receive and change addresses, as wallets do. If your wallet means the key itself, do \
         not use {artefact}.",
        bare.join(", ")
    ))
}

/// `me sysw show`'s line for a record packed before `me` wrote the path.
pub fn bare_record_note(d: &Parsed) -> Option<String> {
    let bare: Vec<String> = (d.keys.iter().enumerate())
        .filter(|(_, k)| k.children.is_empty())
        .map(|(i, k)| key_name(i, k))
        .collect();
    if bare.is_empty() {
        return None;
    }
    Some(format!(
        "warning: the record in this payload is not the text above: it names no path after {} {}, \
         and `me` wrote `/<0;1>/*` there to show it. A machine with older firmware cuts the plate \
         without the path, and Bitcoin Core reads such a plate as another wallet. Do not engrave \
         from this payload. Save the text after `descriptor:` above in a file and pack it again: \
         `me sysw pack --as descriptor --in <FILE> --out <NEW FILE>`.",
        if bare.len() == 1 { "key" } else { "keys" },
        bare.join(", ")
    ))
}

/// The longest descriptor record, `#checksum` included, that fits a plate as a
/// QR alone. Exact: measured with the device's plate code (seedhammer 3f11d13).
const QR_PLATE_MAX: usize = 653;

/// The longest text that can fit a plate without a QR, from the same code: a
/// line holds fewer characters when one of them has a descender, so a record
/// between the two limits may or may not fit. A test-network plate gives a row
/// to its title and holds at most 648, below [`QR_PLATE_MAX`].
const TEXT_PLATE_MAX: usize = 674;

/// What `me` knows about a descriptor record too long for a QR plate.
/// `md1_carries`: whether `--as md1` would pack the same input.
pub fn plate_size_warning(len: usize, test_network: bool, md1_carries: bool) -> Option<String> {
    if len <= QR_PLATE_MAX {
        return None;
    }
    let verdict = if test_network || len > TEXT_PLATE_MAX {
        "too long for any descriptor plate. The device will refuse to engrave it."
    } else {
        "too long for a QR plate. The device may refuse it as too large for one plate."
    };
    let way = if md1_carries {
        "Use `--as md1` instead: it splits the wallet over several cards."
    } else {
        "`--as md1` cannot carry this wallet as written; run it to see why."
    };
    Some(format!(
        "warning: this record is {len} characters, {verdict} {way}"
    ))
}

/// Whether a key's origin agrees with its own depth and child number: the
/// origin has `depth` steps and, at depth 1 or more, its last step IS the
/// child number (hardened bit included). The root has child number zero.
pub fn origin_agrees(k: &Key) -> bool {
    k.origin.len() == usize::from(k.depth)
        && k.origin.last().copied().unwrap_or(0) == k.child_number
}

fn origin_clause(k: &Key) -> String {
    let path = k
        .origin
        .iter()
        .map(|e| step_string(*e))
        .collect::<Vec<_>>()
        .join("/");
    let origin = if k.origin_explicit {
        format!("`{path}`")
    } else {
        format!("`{path}` (implied by the script; the input gave no `[…]` origin)")
    };
    if k.origin.len() != usize::from(k.depth) {
        let n = k.origin.len();
        format!(
            "is an xpub at depth {}, but its origin {origin} has {n} step{}",
            k.depth,
            if n == 1 { "" } else { "s" }
        )
    } else if k.depth == 0 {
        format!(
            "has child number {}, but a depth-0 xpub requires child number 0",
            step_string(k.child_number)
        )
    } else {
        format!(
            "is an xpub at depth {} with child number {}, but its origin {origin} \
             ends in {}",
            k.depth,
            step_string(k.child_number),
            step_string(*k.origin.last().unwrap_or(&0))
        )
    }
}

/// One BIP-32 step as `84h` / `0`.
fn step_string(e: u32) -> String {
    if e >= super::cascade::HARDENED {
        format!("{}h", e & !super::cascade::HARDENED)
    } else {
        e.to_string()
    }
}

/// `key @0 ([fp/path]xpub…) uses `/0/*`` — one clause per offender.
fn offending_keys(slots: &[usize], keys: &[Key]) -> String {
    slots
        .iter()
        .map(|i| {
            format!(
                "key {} uses `{}`",
                key_name(*i, &keys[*i]),
                children_string(&keys[*i].children)
            )
        })
        .collect::<Vec<_>>()
        .join(", and ")
}

/// §6 row 29. The reasoning — why an address is not a thing to engrave — is
/// §10's, and it stays OUTSIDE the quote per the walk-W5 rule.
pub fn bitcoin_address() -> Refusal {
    Refusal::new(
        Row::BitcoinAddress,
        "that is a bitcoin address, not a descriptor. No program on the device \
         consumes an address record.",
    )
}

// ───────────────────────────────────────────────────────────────────────────
// §5.1 — the multi-record split
// ───────────────────────────────────────────────────────────────────────────

/// §6 row 36. Applies ONLY when the whole input does not parse as one
/// descriptor: naming `--as` here would send the operator to a whole-file read
/// that refuses with a message false about the file.
pub fn multi_record_descriptor(index: usize) -> Refusal {
    Refusal::new(
        Row::MultiRecordDescriptor,
        format!(
            "record {index} is a wallet descriptor. A descriptor is packed ALONE: run \
             `me sysw pack --as <descriptor|md1>` with just the descriptor -- one \
             container cannot yet carry a descriptor plus other records. The other \
             records pack without `--as`, as usual."
        ),
    )
}

pub(super) fn fixed_chain(d: &Parsed) -> Option<u32> {
    let one = |k: &Key| match k.children.as_slice() {
        [Derivation::Child { index, .. }, Derivation::Wildcard { .. }] => Some(*index),
        _ => None,
    };
    let chain = one(d.keys.first()?)?;
    if d.keys.iter().any(|k| one(k) != Some(chain)) {
        return None;
    }
    Some(chain)
}

/// A descriptor with one fixed chain. In a wallet export `/0/*` stands for the
/// receive AND the change addresses (Fully Noded's Wallet-Export-Spec, BDK's
/// `change_descriptor()`); the record holds what is written, and `me` says so.
pub fn one_chain_warning(d: &Parsed) -> Option<String> {
    let chain = fixed_chain(d)?;
    Some(if chain == 0 {
        "warning: this descriptor makes the receive addresses only (`/0/*`). The wallet's \
         change addresses (`/1/*`) are NOT in it: a wallet restored from this plate alone \
         does not show the money there. If your wallet software can give the descriptor \
         with `<0;1>/*`, pack that one instead; if not, make a second plate from its \
         change descriptor (`/1/*`)."
            .to_string()
    } else {
        format!(
            "warning: this descriptor makes only the addresses under `/{chain}/*`. A wallet \
             restored from this plate alone does not show money at any other address."
        )
    })
}

/// The descriptor `me` suggests for a bare key its promotion refused — the
/// executable half of §6's promotion rows.
pub fn suggested_descriptor_for(path: &[u32], k: &Key) -> Option<String> {
    let script = purpose_script(path)?;
    // §6h: the remedy must be EXECUTABLE. It carries the operator's own key IN
    // FULL — [`key_display`]'s elision is for text that NAMES a key, never for
    // text they are told to run, and an elided key in a "supply the descriptor"
    // line is a placeholder wearing their fingerprint.
    let key = format!(
        "{}{}/<0;1>/*",
        origin_prefix(k),
        k.as_supplied
            .rsplit(']')
            .next()
            .unwrap_or(&k.as_supplied)
            .split('/')
            .next()
            .unwrap_or_default()
    );
    Some(match script {
        Script::P2PKH => format!("pkh({key})"),
        Script::P2WPKH => format!("wpkh({key})"),
        Script::P2SH_P2WPKH => format!("sh(wpkh({key}))"),
        Script::P2TR => format!("tr({key})"),
        Script::P2WSH => format!("wsh(sortedmulti(<k>,{key},<the other cosigners>))"),
        Script::P2SH_P2WSH => format!("sh(wsh(sortedmulti(<k>,{key},<the other cosigners>)))"),
        Script::P2SH => format!("sh(sortedmulti(<k>,{key},<the other cosigners>))"),
    })
}

/// **The script a purpose step implies, or `None` when `me` will not guess.**
///
/// The mapping is HARDENED-ONLY and the set is closed. The previous `_ =>
/// P2PKH` fallback swallowed everything else — including an UNHARDENED purpose,
/// a real coordinator export bug — and handed the operator a LEGACY P2PKH
/// remedy for a native-segwit key (measured on
/// `promotion/11-origin-unhardened-refused`: `[4bbaa801/84/0/0]zpub…` got
/// `pkh(…)`). The remedy was executable and admitted, so §6h was satisfied and
/// the one test that looks at these remedies passed.
///
/// Refusing to guess is the constellation's own precedent (F-417's md1-narrow
/// ruling: refuse and name, rather than widen to fit a use site). The cost is
/// one sentence; the alternative is a harder restore from a plate cut to a
/// script nobody chose.
fn purpose_script(path: &[u32]) -> Option<Script> {
    let first = path.first()?;
    // Unhardened purposes fall out here rather than through `wrapping_sub`:
    // `m/84/0/0` is NOT `m/84h/0h/0h`, and treating them as one is the guess.
    if *first < super::cascade::HARDENED {
        return None;
    }
    Some(match first - super::cascade::HARDENED {
        44 => Script::P2PKH,
        49 => Script::P2SH_P2WPKH,
        84 => Script::P2WPKH,
        86 => Script::P2TR,
        45 => Script::P2SH,
        48 => {
            if path.len() == 4 && path[3] == super::cascade::HARDENED + 1 {
                Script::P2SH_P2WSH
            } else {
                Script::P2WSH
            }
        }
        _ => return None,
    })
}

/// §6's gloss on a recognised-but-not-inferable purpose — the spec's own
/// *"— taproot single-sig"* on the `m/86'/0'/0'` row, generalised to the other
/// two purposes that reach this refusal.
fn purpose_gloss(path: &[u32]) -> &'static str {
    match purpose_script(path) {
        Some(Script::P2TR) => " -- taproot single-sig",
        Some(Script::P2WSH) | Some(Script::P2SH_P2WSH) => " -- a multisig cosigner account",
        Some(Script::P2SH) => " -- a legacy multisig account",
        _ => "",
    }
}

#[cfg(test)]
mod exit_class_tests {
    use super::Row;

    /// R13's table test: every §6 row, each with its expected code as a
    /// literal (not a restated predicate). It must cover [`Row::ALL`] exactly.
    #[test]
    fn every_row_maps_to_its_exit_class() {
        let table: &[(Row, u8)] = &[
            (Row::Unparseable, 2),
            (Row::EmptyFile, 2),
            (Row::WhitespaceOnly, 2),
            (Row::AsOmitted, 8),
            (Row::JsonInnerMalformed, 2),
            (Row::BlueWalletNoName, 2),
            (Row::BlueWalletNoFormat, 2),
            (Row::BlueWalletZeroCosigners, 2),
            (Row::BlueWalletPolicyCount, 2),
            (Row::BlueWalletNoOrigin, 2),
            (Row::BlueWalletBadFingerprint, 2),
            (Row::MultiUnderDescriptor, 2),
            (Row::Miniscript, 2),
            (Row::Md1FixedIndex, 2),
            (Row::ThresholdExceedsKeys, 2),
            (Row::ThresholdBelowOne, 2),
            (Row::KeyCountExceeded, 2),
            (Row::KeyIdentity, 2),
            (Row::KeyIdentityDuplicate, 2),
            (Row::MixedNetwork, 8),
            (Row::UnsupportedKeyVersion, 2),
            (Row::TaprootMultisig, 2),
            (Row::PromotionPathNotInferable, 2),
            (Row::PromotionAccountNotZero, 2),
            (Row::PromotionFingerprintNoPath, 2),
            (Row::PromotionMultisigCosignerKey, 2),
            (Row::PromotionTestnetKey, 2),
            (Row::BitcoinAddress, 2),
            (Row::MultiInSingleKeyScript, 2),
            (Row::KeyInScriptSlot, 2),
            (Row::UseSiteHardened, 2),
            (Row::UseSiteNonConsecutive, 2),
            (Row::UseSiteOutOfSet, 2),
            (Row::Md1NoWildcard, 2),
            (Row::MultiRecordDescriptor, 2),
            (Row::Md1OriginMismatch, 2),
        ];
        assert_eq!(table.len(), Row::ALL.len(), "the table must list every row");
        for &row in Row::ALL {
            assert!(
                table.iter().any(|(r, _)| *r == row),
                "{row:?} is not in the table"
            );
        }
        for &(row, want) in table {
            assert_eq!(
                Some(row.class()),
                mnemonic_io_lib::exit::Bits::from_code(want),
                "{row:?}"
            );
        }
    }
}
