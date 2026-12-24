//! `me`'s rune set for a `text:` record against the SeedHammer fork's own plate
//! fonts (F-706), read from the `third_party/seedhammer` submodule.

use mnemonic_engrave::sysw::record::plate_has_glyph;

/// The runes a fork font file draws, as `font/vector/font.go` reads it: a
/// little-endian u16 ascent and height, then one `advance, start, end` entry of
/// three u16 for each rune below 0x7F; `Decode` finds a rune when its advance
/// is not zero.
fn glyphs(face: &str) -> Vec<char> {
    let path = format!(
        "{}/../../third_party/seedhammer/font/{face}/{face}.bin",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(&path).unwrap_or_else(|e| {
        panic!("{path}: {e} (run: git submodule update --init third_party/seedhammer)")
    });
    (0u8..0x7f)
        .filter(|&r| {
            let at = 4 + usize::from(r) * 6;
            u16::from_le_bytes([data[at], data[at + 1]]) != 0
        })
        .map(char::from)
        .collect()
}

#[test]
fn plate_glyph_set_is_the_seedhammer_forks() {
    // The free-text plate is cut in the face the operator picks on the device.
    let (sh, constant) = (glyphs("sh"), glyphs("constant"));
    let differ: Vec<char> = (char::MIN..=char::MAX)
        .filter(|&c| plate_has_glyph(c) != (c == '\n' || sh.contains(&c) && constant.contains(&c)))
        .collect();
    assert!(
        differ.is_empty(),
        "plate_has_glyph and the fork's plate fonts differ on {} runes, the first: {:?}",
        differ.len(),
        &differ[..differ.len().min(10)]
    );
}
