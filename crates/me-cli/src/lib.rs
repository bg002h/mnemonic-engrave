//! `mnemonic-engrave` (`me`) — converts public constellation strings
//! (md1/mk1/mt1) into NFC NDEF payloads for SeedHammer II. Refuses the secret
//! ms1.

pub mod bundle;
pub mod card_fault;
pub mod classify;
pub mod coin_type;
pub mod csid_warn;
/// Wallet-descriptor input — `SPEC_descriptor_input.md`, S1.
///
/// **`doc(hidden)` but lib-PUBLIC, deliberately** (PLAN-r1's C2): public so
/// `tests/descriptor_seam.rs` can call the admission predicate and the gate
/// directly, as the codex32 seam already calls `sysw::classify`; hidden so the
/// published API surface stays a deliberate choice rather than a side effect of
/// where the tests live.
#[doc(hidden)]
pub mod descriptor;
/// Channel and destination IO — **now the `mnemonic-io-lib` crate**, re-exported
/// under the name `me` already used it by so the seam is a dependency edge
/// rather than a rename. Nothing in it may name a record `Class`: it is a
/// dependency of this crate, so a `Class`-shaped item there is a cyclic package
/// dependency, and an inherent `impl` on `Class` there is `error[E0116]`.
pub use mnemonic_io_lib as io;
pub mod manifest;
pub mod ndef;
pub mod preview;
pub mod seal;
pub mod seating;
pub mod sysw;
pub mod validate;

use classify::{ClassifyError, Format};

/// Failure modes of the end-to-end conversion.
#[derive(Debug)]
pub enum ConvertError {
    /// Could not classify the HRP.
    Classify(ClassifyError),
    /// `ms1` was supplied — refused: secret material must never go over RF.
    RefusedSecret,
    /// The md1/mk1 string failed validation.
    Validate(validate::ValidateError),
    /// NDEF encoding failed (e.g. string too long for one record).
    Ndef(ndef::NdefError),
}

impl ConvertError {
    /// The exit code (`SPEC_constellation_exit_codes.md` §3). Every arm is an
    /// INVALID input: an ms1 is an input the converter has no flag to take (the
    /// spec's worked table places "an ms1 to `me --hex`" at 2). The match is
    /// exhaustive on purpose (R13): a new variant does not compile until it is
    /// classified.
    pub fn exit_code(&self) -> u8 {
        use mnemonic_io_lib::exit;
        match self {
            ConvertError::Classify(_)
            | ConvertError::RefusedSecret
            | ConvertError::Validate(_)
            | ConvertError::Ndef(_) => exit::INVALID,
        }
    }
}

impl std::fmt::Display for ConvertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConvertError::Classify(e) => write!(f, "{e}"),
            ConvertError::RefusedSecret => write!(
                f,
                "refusing to emit ms1 over NFC: ms1 is secret seed entropy and must never be \
                 transmitted by radio (RF eavesdropping risk). Enter it by hand on the device: \
                 Backup Wallet > Input Seed > M*1 STRING."
            ),
            ConvertError::Validate(e) => write!(f, "{e}"),
            ConvertError::Ndef(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for ConvertError {}

/// Conservative single-plate text budget. SeedHammer's 85x85mm text layout
/// wraps ~35 chars/line over ~20 usable lines; with a QR present, far less.
/// This is an advisory pre-check — the firmware still backstops with ErrTooLarge.
const PLATE_TEXT_BUDGET: usize = 300;

/// Reports whether a string is long enough to risk overflowing one plate.
pub fn exceeds_plate_budget(s: &str) -> bool {
    s.trim().len() > PLATE_TEXT_BUDGET
}

/// Validate one public constellation string and return its TLV-wrapped NDEF
/// bytes. Refuses `ms1`. The input is trimmed; the verbatim trimmed string is
/// what gets encoded (and later engraved).
pub fn convert(input: &str) -> Result<Vec<u8>, ConvertError> {
    let s = input.trim();
    let fmt = classify::classify(s).map_err(ConvertError::Classify)?;
    if fmt == Format::Ms {
        return Err(ConvertError::RefusedSecret);
    }
    validate::validate(fmt, s).map_err(ConvertError::Validate)?;
    ndef::encode_text_tlv(s).map_err(ConvertError::Ndef)
}

#[cfg(test)]
mod tests {

    /// R13's table test: EVERY ConvertError variant is INVALID (2), each
    /// listed with a literal. An ms1 to the converter is the spec's worked
    /// example. The `match` has no wildcard, so a new variant fails to
    /// compile here until it is listed.
    #[test]
    fn every_convert_error_maps_to_its_exit_code() {
        use super::{classify, ndef, validate, ConvertError as C};
        let table: Vec<(C, u8)> = vec![
            (C::Classify(classify::ClassifyError::NoSeparator), 2),
            (C::RefusedSecret, 2),
            (C::Validate(validate::ValidateError::Mt), 2),
            (C::Ndef(ndef::NdefError::TooLong(1)), 2),
        ];
        let mut seen = [false; 4];
        for (e, want) in &table {
            seen[match e {
                C::Classify(_) => 0,
                C::RefusedSecret => 1,
                C::Validate(_) => 2,
                C::Ndef(_) => 3,
            }] = true;
            assert_eq!(e.exit_code(), *want, "{e}");
        }
        assert!(seen.iter().all(|&x| x), "the table must list every variant");
    }
    use super::*;

    const MD1_VALID: &str = "md1pqqgqpsqw3qj3kpgceney";

    // A2/F5: a 94-symbol md1 generated by md-codec 0.36's OWN `wrap_payload`
    // (405 bits = 81 data + 13 checksum symbols, one past the codex32
    // regular-code 93-symbol cap). 0.36 admitted it (BCH-clean but structurally
    // out-of-domain); md-codec ≥0.40 rejects it fail-closed via
    // `StringSymbolCountOutOfRange`. `me` must refuse to stamp "validated" on a
    // string an updated decoder would reject. Fixture literal is deterministic
    // (see design/agent-reports/me-testing-hardening-impl-log.md Step 4 for the
    // reproducible generator).
    const OVERLEN_MD1: &str =
        "md15kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95zfqq6yyhmu3j8";

    #[test]
    fn refuses_overlength_md1() {
        let result = convert(OVERLEN_MD1);
        assert!(
            result.is_err(),
            "over-length (94-symbol) md1 must be refused (md-codec ≥0.40 fail-closed guard)"
        );
        let err = result.unwrap_err();
        let msg = format!("{err}");
        assert!(
            matches!(err, ConvertError::Validate(_)),
            "expected a Validate error, got: {msg}"
        );
        // Fail-closed StringSymbolCountOutOfRange path (tolerant of wording).
        assert!(
            msg.contains("symbols") && msg.contains("caps"),
            "expected symbol-count-cap wording, got: {msg}"
        );
    }

    // A3/F4: md-codec's unwrap_string leniently STRIPS interior '-'/whitespace
    // before BCH-verify, but convert() engraves the raw (trimmed) input verbatim
    // — so a stray interior separator gets embedded in the NDEF payload though
    // the checksum never covered it. Refuse such non-canonical md1 fail-closed.
    #[test]
    fn refuses_noncanonical_md1_interior_dash() {
        let r = convert("md1yqpqq-xqq8xtwhw4xwn4qh");
        assert!(r.is_err(), "interior '-' in md1 must be refused");
        assert!(matches!(r, Err(ConvertError::Validate(_))));
    }

    #[test]
    fn refuses_noncanonical_md1_interior_space() {
        let r = convert("md1yqpqq xqq8xtwhw4xwn4qh");
        assert!(r.is_err(), "interior space in md1 must be refused");
        assert!(matches!(r, Err(ConvertError::Validate(_))));
    }

    #[test]
    fn refuses_noncanonical_md1_interior_newline() {
        // Interior newline is not leading/trailing, so trim() leaves it — convert
        // path only (the bundle path line-splits before validating, per R0 N2).
        let r = convert("md1yqpqq\nxqq8xtwhw4xwn4qh");
        assert!(r.is_err(), "interior newline in md1 must be refused");
        assert!(matches!(r, Err(ConvertError::Validate(_))));
    }

    #[test]
    fn noncanonical_md1_error_names_char_and_byte_position() {
        // '-' sits at byte offset 8 in "md1yqpqq-…" (md1yqpqq == 8 ASCII bytes).
        let msg = format!("{}", convert("md1yqpqq-xqq8xtwhw4xwn4qh").unwrap_err());
        assert!(msg.contains("'-'"), "should name the offending char: {msg}");
        assert!(
            msg.contains("byte 8"),
            "should name the byte position: {msg}"
        );
    }

    #[test]
    fn clean_md1_trailing_newline_is_byte_identical() {
        // Positive regression guard (A3 acceptance b): a trailing '\n' (typical
        // stdin pipe) is trimmed; the refusal must NOT fire on post-trim-clean
        // input, and the emitted bytes are identical with or without it.
        let without = convert("md1pqqgqpsqw3qj3kpgceney").unwrap();
        let with = convert("md1pqqgqpsqw3qj3kpgceney\n").unwrap();
        assert_eq!(without, with, "trailing newline must not change output");
    }

    #[test]
    fn converts_md1_to_ndef() {
        let bytes = convert(MD1_VALID).unwrap();
        assert_eq!(ndef::decode_text_tlv(&bytes).as_deref(), Some(MD1_VALID));
    }

    /// An mt1 string (from mt-codec's pinned "even" vector) converts to NDEF
    /// for single-string NFC delivery, exactly as md1/mk1 do; a damaged one is
    /// refused rather than corrected, because the converter transmits verbatim.
    #[test]
    fn converts_mt1_to_ndef_and_refuses_damage() {
        const MT1: &str =
            "mt1p64chqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023sdu3a3jt9kk9kf";
        let bytes = convert(MT1).unwrap();
        assert_eq!(ndef::decode_text_tlv(&bytes).as_deref(), Some(MT1));
        let mut bad = MT1.to_string();
        bad.pop();
        bad.push('y');
        assert!(matches!(
            convert(&bad),
            Err(ConvertError::Validate(validate::ValidateError::Mt))
        ));
    }

    #[test]
    fn refuses_ms1() {
        let err = convert("ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f").unwrap_err();
        assert!(matches!(err, ConvertError::RefusedSecret));
    }

    #[test]
    fn rejects_unknown_hrp() {
        assert!(matches!(convert("xx1qqqq"), Err(ConvertError::Classify(_))));
    }

    #[test]
    fn flags_plate_overflow_risk() {
        // A string longer than the ~ one-plate text budget should be flagged.
        assert!(super::exceeds_plate_budget(&"q".repeat(400)));
        assert!(!super::exceeds_plate_budget("md1pqqgqpsqw3qj3kpgceney"));
    }
}
