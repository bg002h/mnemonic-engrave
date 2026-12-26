//! Wire format constants — SPEC_systemwide_payloads §4, §4.1, §12.5.
//!
//! The header layout is EPD §6's, byte for byte, so the two containers stay
//! structurally comparable and one decoder's bounds reasoning transfers to the
//! other. Only the magic differs.

/// §4.1. Eight bytes, matching `MNEMBLOB`'s width so both containers present a
/// same-width discriminator at offset 0.
pub const MAGIC: [u8; 8] = *b"MNEMSYSW";

/// §4. Fixed and normative, for the same reason `seal::PayloadAddr` is: any
/// other value produces a blob the device never looks at. A full megabyte below
/// the Sealed Payload region at `0x10E00000`, so an overrun in either direction
/// hits unprogrammed flash rather than the other feature's data.
pub const REGION_ADDR: u32 = 0x10D0_0000;

/// 64 KiB — 16 × 4 KiB sectors.
pub const REGION_LEN: usize = 65_536;

/// §12.5. Over the NORMALISED string, host and device.
///
/// 215 = `bip39::LongestWord` (8) × 24 words + 23 separators. NOT
/// `passphrase::MaxLen`, which is 100 and is by its own comment "a plate-capacity
/// limit chosen for legibility" — a fact about steel, not about entry.
pub const PASSPHRASE_MAX: usize = 215;

/// §12.5. Generated-mode word count.
pub const WORDS_MIN: usize = 2;
pub const WORDS_MAX: usize = 24;
pub const WORDS_DEFAULT: usize = 12;

pub const VERSION: u8 = 0x01;
pub const KDF_PBKDF2_SHA256: u8 = 0x01;
pub const AEAD_AES256GCM: u8 = 0x01;
pub const HEADER_LEN: usize = 52;
pub const SALT_LEN: usize = 16;
pub const IV_LEN: usize = 12;
pub const TAG_LEN: usize = 16;

/// RAISED from 8191 to 32,734 — the ceiling on what one payload can deliver.
///
/// 8191 was the NFC SCAN BUFFER minus one (`gui/scan.go` allocates `8*1024` and
/// signals overflow when the buffer is exactly FULL), and `sysw` inherited it
/// unchanged. That capped the FLASH path at an eighth of its own region for a
/// reason belonging to a transport it never uses: a `sysw` container reaches
/// the device by `picotool` at `0x10D00000`, never on a tag. A RECORD on a tag
/// is still bound by the scan buffer, and that is a different limit on a
/// different thing. `seal`'s own `MAX_SECTION_LEN` stays 8191 and stays FROZEN
/// as a bound every reader and writer shares; a MNEMBLOB payload is never read
/// through the scan buffer either.
///
/// The formula preserves the property 8191 had — and it is the property the
/// readers' no-wrap reasoning rests on — that TWO maxed sections plus header
/// plus tag still fit the region:
///
/// ```text
/// (REGION_LEN - HEADER_LEN - TAG_LEN) / 2 = (65536 - 52 - 16) / 2 = 32734
/// ```
///
/// A round 32,768 would break it by 34 bytes. That is why the cap is an ugly
/// number, and both halves of the reason are const-asserted below.
pub const MAX_SECTION_LEN: usize = (REGION_LEN - HEADER_LEN - TAG_LEN) / 2;

/// The property the formula exists to preserve, asserted at COMPILE time: two
/// maxed sections plus header plus tag still fit the region.
const _: () = assert!(HEADER_LEN + 2 * MAX_SECTION_LEN + TAG_LEN <= REGION_LEN);
/// ...and a round 32,768 would NOT — by 34 bytes. Asserted so nobody "tidies"
/// the constant into a power of two later.
const _: () = assert!(HEADER_LEN + 2 * 32_768 + TAG_LEN > REGION_LEN);
pub const MIN_ITERATIONS: u32 = 100_000;
pub const MAX_ITERATIONS: u32 = 2_000_000;

/// `passphrase::MaxLen` is 100 and MUST NOT bound this path — applying it would
/// make every long generated passphrase unenterable, which is the
/// host-seals-what-the-device-refuses shape that cost this cycle three separate
/// defects. A const assertion, so it fails the BUILD rather than a test.
const _: () = assert!(PASSPHRASE_MAX > 100);
// `% 4096 == 0`, not `is_multiple_of`: that method is UNSTABLE on the Rust
// the release workflow builds with, so it compiled here and failed every
// cross-target job. A local toolchain newer than CI's is a difference the local
// gates cannot see.
// clippy on a NEWER toolchain demands `is_multiple_of`; the Rust the release
// workflow builds with rejects it as unstable. The lint is silenced rather than
// obeyed because CI is the constraint that matters -- obeying it broke every
// cross-target build job.
// `manual_is_multiple_of` does not exist on CI's PINNED clippy (0.1.85)
// either, so naming it below is itself an unknown lint there under
// `-D warnings` (F-361) — `unknown_lints` must be allowed too, for the
// toolchain where the lint being allowed does not exist yet.
#[allow(unknown_lints)]
#[allow(clippy::manual_is_multiple_of)]
const _: () = assert!(REGION_LEN % 4096 == 0);
const _: () = assert!((REGION_ADDR as usize + REGION_LEN) <= 0x10E0_0000);

/// The 52-byte header. EPD §6's layout byte for byte — only the magic differs —
/// so one decoder's bounds reasoning transfers to the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Header {
    /// 0 when nothing is encrypted.
    pub iterations: u32,
    pub salt: [u8; SALT_LEN],
    pub iv: [u8; IV_LEN],
    pub pub_len: u32,
    /// 0 when nothing is encrypted — and then there is no tag either.
    pub ct_len: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    TooShort(usize),
    BadMagic,
    UnknownVersion(u8),
    /// The reserved byte 11 is not 0 (R51).
    ReservedBits,
    UnknownKdf(u8),
    UnknownAead(u8),
    SectionTooLong,
    Iterations(u32),
    /// Nothing is encrypted, and this field, which only a sealed container uses,
    /// is not zero.
    UnsealedField(&'static str),
}

impl WireError {
    /// The text of R51 for its two faults, and the text for a field that is set in
    /// an unsealed container. The device says the same.
    pub fn holder_text(&self) -> Option<String> {
        match self {
            WireError::UnknownVersion(n) => Some(format!(
                "payload version {n} is not one this release reads (it reads {VERSION})"
            )),
            WireError::ReservedBits => Some("payload: reserved bits are not 0".into()),
            WireError::UnsealedField(field) => Some(format!(
                "payload: {field} must be zero when nothing is encrypted"
            )),
            _ => None,
        }
    }
}

impl Header {
    pub fn sealed(&self) -> bool {
        self.ct_len > 0
    }

    pub fn encode(&self) -> [u8; HEADER_LEN] {
        let s = self.sealed();
        let mut out = [0u8; HEADER_LEN];
        out[..8].copy_from_slice(&MAGIC);
        out[8] = VERSION;
        out[9] = if s { KDF_PBKDF2_SHA256 } else { 0 };
        out[10] = if s { AEAD_AES256GCM } else { 0 };
        out[11] = 0; // reserved
        out[12..16].copy_from_slice(&self.iterations.to_be_bytes());
        out[16..32].copy_from_slice(&self.salt);
        out[32..44].copy_from_slice(&self.iv);
        out[44..48].copy_from_slice(&self.pub_len.to_be_bytes());
        out[48..52].copy_from_slice(&self.ct_len.to_be_bytes());
        out
    }

    /// Parse and bound-check. **Every check runs before any KDF work** — the
    /// firmware has no active watchdog, so an unbounded iteration count is a
    /// hang, and both section lengths are attacker-controlled until proven
    /// otherwise. Nothing below may be used for arithmetic before its bound.
    pub fn parse(buf: &[u8]) -> Result<Self, WireError> {
        if buf.len() < HEADER_LEN {
            return Err(WireError::TooShort(buf.len()));
        }
        if buf[..8] != MAGIC {
            return Err(WireError::BadMagic);
        }
        if buf[8] != VERSION {
            return Err(WireError::UnknownVersion(buf[8]));
        }
        if buf[11] != 0 {
            return Err(WireError::ReservedBits);
        }
        let mut salt = [0u8; SALT_LEN];
        let mut iv = [0u8; IV_LEN];
        salt.copy_from_slice(&buf[16..32]);
        iv.copy_from_slice(&buf[32..44]);
        let h = Header {
            iterations: u32::from_be_bytes(buf[12..16].try_into().unwrap()),
            salt,
            iv,
            pub_len: u32::from_be_bytes(buf[44..48].try_into().unwrap()),
            ct_len: u32::from_be_bytes(buf[48..52].try_into().unwrap()),
        };
        if h.pub_len as usize > MAX_SECTION_LEN || h.ct_len as usize > MAX_SECTION_LEN {
            return Err(WireError::SectionTooLong);
        }
        if h.sealed() {
            if buf[9] != KDF_PBKDF2_SHA256 {
                return Err(WireError::UnknownKdf(buf[9]));
            }
            if buf[10] != AEAD_AES256GCM {
                return Err(WireError::UnknownAead(buf[10]));
            }
            if !(MIN_ITERATIONS..=MAX_ITERATIONS).contains(&h.iterations) {
                return Err(WireError::Iterations(h.iterations));
            }
        } else {
            // One payload has one container: a byte here would be read by nobody.
            for (field, bytes) in [
                ("kdf", 9..10),
                ("aead", 10..11),
                ("iterations", 12..16),
                ("salt", 16..32),
                ("iv", 32..44),
            ] {
                if buf[bytes].iter().any(|&b| b != 0) {
                    return Err(WireError::UnsealedField(field));
                }
            }
        }
        Ok(h)
    }

    /// Total on-wire length, tag included. Safe only AFTER [`Header::parse`],
    /// which is what proves both lengths are bounded and the sum cannot wrap.
    pub fn total_len(&self) -> usize {
        HEADER_LEN
            + self.pub_len as usize
            + self.ct_len as usize
            + if self.sealed() { TAG_LEN } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_is_distinguishable_from_the_sealed_payload_container() {
        assert_eq!(MAGIC.len(), 8);
        assert_ne!(&MAGIC[..], b"MNEMBLOB");
    }

    /// GRAFT 1 — the section cap is RAISED HERE and FROZEN in `seal`.
    ///
    /// **BOTH constants are asserted**, because a test that only checked the
    /// raise would pass if someone edited the FROZEN container's constant
    /// instead: there are two `MAX_SECTION_LEN` in this crate and only one of
    /// them moves.
    #[test]
    fn the_section_cap_is_raised_here_and_frozen_in_seal() {
        assert_eq!(MAX_SECTION_LEN, 32_734, "sysw's cap, raised from 8191");
        assert_eq!(
            crate::seal::wire::MAX_SECTION_LEN,
            8191,
            "seal is FROZEN and may not move with it"
        );
        // The property the formula exists to preserve is a CONST assertion
        // beside the constant itself, not a runtime one here: a check that
        // fails the BUILD is strictly stronger than one that fails a test.
    }

    /// §4's clearance argument, as arithmetic rather than prose.
    #[test]
    fn the_region_clears_everything_it_must() {
        let end = REGION_ADDR as usize + REGION_LEN;
        assert!(
            REGION_ADDR as usize > 0x1013_6000,
            "above the sector picotool touches"
        );
        assert!(
            end <= 0x10E0_0000,
            "a full megabyte below the Sealed Payload region"
        );
        assert!(
            end < 0x10FF_F000,
            "below the top sector --abs-block could clobber"
        );
        assert!(
            end < 0x1100_0000,
            "inside physical flash; past this a write wraps and kills the firmware"
        );
        assert_eq!(REGION_LEN % 4096, 0, "whole 4 KiB sectors");
        assert_eq!(REGION_ADDR as usize % 4096, 0, "sector aligned");
    }

    fn hdr(pub_len: u32, ct_len: u32) -> Header {
        Header {
            iterations: if ct_len > 0 { MIN_ITERATIONS } else { 0 },
            salt: [0; SALT_LEN],
            iv: [0; IV_LEN],
            pub_len,
            ct_len,
        }
    }

    /// Boundary tests, every one of them added because cargo-mutants proved the
    /// suite could not tell `<` from `<=` or `==` here. Hand-written tests
    /// exercise the middle of a range; generated mutants live on its edges.
    #[test]
    fn parse_rejects_a_buffer_one_byte_short_and_accepts_an_exact_one() {
        let buf = hdr(0, 0).encode();
        assert_eq!(
            Header::parse(&buf[..HEADER_LEN - 1]),
            Err(WireError::TooShort(HEADER_LEN - 1))
        );
        assert!(Header::parse(&buf).is_ok(), "exactly HEADER_LEN must parse");
    }

    /// EACH section length is capped INDEPENDENTLY. This is the `||` -> `&&`
    /// mutant, and it is the dangerous one: with `&&`, a payload could blow the
    /// cap on one section as long as the other stayed under it.
    #[test]
    fn each_section_length_is_capped_on_its_own() {
        let max = MAX_SECTION_LEN as u32;
        assert!(
            Header::parse(&hdr(max, 0).encode()).is_ok(),
            "pub_len at the cap is legal"
        );
        assert_eq!(
            Header::parse(&hdr(max + 1, 0).encode()),
            Err(WireError::SectionTooLong)
        );
        assert!(
            Header::parse(&hdr(0, max).encode()).is_ok(),
            "ct_len at the cap is legal"
        );
        assert_eq!(
            Header::parse(&hdr(0, max + 1).encode()),
            Err(WireError::SectionTooLong)
        );
        // And one over on EITHER side while the other is fine — what `&&` would let through.
        assert_eq!(
            Header::parse(&hdr(max + 1, max).encode()),
            Err(WireError::SectionTooLong)
        );
        assert_eq!(
            Header::parse(&hdr(max, max + 1).encode()),
            Err(WireError::SectionTooLong)
        );
    }

    #[test]
    fn iterations_are_bounded_only_when_sealed() {
        let mut h = hdr(0, 10);
        h.iterations = MIN_ITERATIONS - 1;
        assert_eq!(
            Header::parse(&h.encode()),
            Err(WireError::Iterations(MIN_ITERATIONS - 1))
        );
        h.iterations = MAX_ITERATIONS + 1;
        assert_eq!(
            Header::parse(&h.encode()),
            Err(WireError::Iterations(MAX_ITERATIONS + 1))
        );
        h.iterations = MIN_ITERATIONS;
        assert!(Header::parse(&h.encode()).is_ok());
        // Unsealed: iterations are 0 and must NOT be range-checked.
        assert!(Header::parse(&hdr(5, 0).encode()).is_ok());
    }

    /// An unsealed container with any of bytes 9 to 43 set is refused, by the device
    /// too: it reads the same rows (seedhammer `sysw/testdata/`).
    #[test]
    fn an_unsealed_header_holds_zeros_where_a_sealed_one_has_its_fields() {
        let rows: serde_json::Value =
            serde_json::from_str(include_str!("../../testdata/sysw_header_vectors.json")).unwrap();
        let rows = rows.as_array().unwrap();
        let unhex = |s: &str| -> Vec<u8> {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect()
        };
        let good = unhex(rows[0]["blob"].as_str().unwrap());
        for row in rows {
            let name = row["name"].as_str().unwrap();
            let blob = unhex(row["blob"].as_str().unwrap());
            let got = Header::parse(&blob).err().map(|e| e.holder_text());
            let want = row["error"].as_str().map(|e| Some(e.to_string()));
            assert_eq!(got, want, "{name}");
            if let Some(at) = name.strip_prefix("byte_") {
                let mut changed = good.clone();
                changed[at.parse::<usize>().unwrap()] = 1;
                assert_eq!(blob, changed, "{name}");
            }
        }
        // Two containers, and each byte of 9 to 43.
        assert_eq!(rows.len(), 2 + 35);
    }

    #[test]
    fn total_len_counts_the_tag_only_when_sealed() {
        assert_eq!(hdr(7, 0).total_len(), HEADER_LEN + 7);
        assert_eq!(hdr(7, 9).total_len(), HEADER_LEN + 7 + 9 + TAG_LEN);
    }

    #[test]
    fn a_header_round_trips() {
        let h = Header {
            iterations: MIN_ITERATIONS,
            salt: [7; SALT_LEN],
            iv: [9; IV_LEN],
            pub_len: 11,
            ct_len: 13,
        };
        assert_eq!(Header::parse(&h.encode()).unwrap(), h);
    }

    /// The measured maximum, so a 24-word passphrase is enterable. Getting this
    /// from `passphrase::MaxLen` (100) would make every long generated
    /// passphrase unopenable — the same host-seals-what-the-device-refuses shape
    /// that cost this cycle three separate defects.
    #[test]
    fn passphrase_max_admits_the_longest_generated_passphrase() {
        let longest = bip39::Language::English
            .word_list()
            .iter()
            .map(|w| w.len())
            .max()
            .unwrap();
        assert_eq!(longest, 8, "BIP-39 English longest word");
        assert_eq!(PASSPHRASE_MAX, longest * WORDS_MAX + (WORDS_MAX - 1));
    }
}
