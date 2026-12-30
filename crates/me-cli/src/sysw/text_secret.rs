//! Does the text of a `text:` record read as a secret?
//!
//! Free text is not a secret kind (SPEC_systemwide_payloads §3.3.1): `pack`
//! never encrypts it, whatever it says. This changes no class and no payload.
//! It only lets `me sysw pack` tell a person whose text holds a seed that the
//! text stays readable.
//!
//! What it reads: 12, 15, 18, 21 or 24 English BIP-39 words in a row whose
//! checksum holds, with only spaces, line breaks, digits and marks between them;
//! a whole ms1 string, also in groups; an extended private key (`xprv` and its
//! like) and a private key in WIF. It does not read a seed with a wrong or
//! missing word, with words cut to four letters or with other words between them
//! ("1st", "Word 1:"), another language, a private key cut over two lines or into
//! groups, or a key in hex: silence is no proof that a text is harmless.

use zeroize::{Zeroize, Zeroizing};

use crate::descriptor::base58;

/// What a text reads as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    SeedPhrase,
    Ms1,
    PrivateKey,
}

impl Reads {
    /// The kind, for a sentence. Never any of the text.
    pub fn name(self) -> &'static str {
        match self {
            Reads::SeedPhrase => "a BIP-39 seed phrase",
            Reads::Ms1 => "an ms1 string",
            Reads::PrivateKey => "a private key",
        }
    }
}

/// The first kind of secret that `text` reads as, or `None`.
pub fn reads_as_secret(text: &str) -> Option<Reads> {
    if holds_seed_phrase(text) {
        Some(Reads::SeedPhrase)
    } else if holds_ms1(text) {
        Some(Reads::Ms1)
    } else if holds_private_key(text) {
        Some(Reads::PrivateKey)
    } else {
        None
    }
}

fn holds_seed_phrase(text: &str) -> bool {
    let lower = Zeroizing::new(text.to_ascii_lowercase());
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    let list = bip39::Language::English;
    words.split(|w| list.find_word(w).is_none()).any(|run| {
        [12, 15, 18, 21, 24].iter().any(|&n| {
            run.windows(n).any(|w| {
                let phrase = Zeroizing::new(w.join(" "));
                bip39::Mnemonic::parse_in_normalized(list, &phrase).is_ok()
            })
        })
    })
}

/// Read with every mark and space dropped, for a card written in groups. The
/// codec takes 48 to 93 or 125 to 127 characters, and the alphabet has none of
/// `1`, `b`, `i` and `o`, so each such length is tried up to the first of those
/// after `ms1`: text after the card does not hide it.
fn holds_ms1(text: &str) -> bool {
    let mut joined = Zeroizing::new(String::with_capacity(text.len()));
    joined.extend(
        text.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase()),
    );
    joined.match_indices("ms1").any(|(at, _)| {
        let data = joined[at + 3..].bytes().take(124);
        let most = 3 + data.take_while(|b| !b"1bio".contains(b)).count();
        (48..=93)
            .chain(125..=127)
            .take_while(|n| *n <= most)
            .any(|n| {
                ms_codec::codex32::Codex32String::from_string(joined[at..at + n].to_string())
                    .is_ok()
            })
    })
}

fn holds_private_key(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        // WIF has 51 or 52 characters, an extended key 111.
        .filter(|t| matches!(t.len(), 51 | 52 | 111))
        .filter_map(base58::decode_check)
        .any(|mut raw| {
            let private = match raw.len() {
                78 => raw[45] == 0,
                33 => matches!(raw[0], 0x80 | 0xef),
                34 => matches!(raw[0], 0x80 | 0xef) && raw[33] == 1,
                _ => false,
            };
            raw.zeroize();
            private
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon abandon about";
    /// The BIP-93 test vector 1 secret, a public test string.
    const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
    /// BIP-32 test vector 1, chain m.
    const XPRV: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";
    const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

    /// WIF of the 32 bytes 00..01, made here so that no key stands in the source.
    fn wif(version: u8, compressed: bool) -> String {
        let mut raw = vec![version];
        raw.extend([0u8; 31]);
        raw.push(1);
        if compressed {
            raw.push(1);
        }
        base58::encode_check(&raw)
    }

    #[test]
    fn a_seed_phrase_is_read_however_it_is_laid_out() {
        let numbered: String = (1..)
            .zip(SEED.split_whitespace())
            .fold(String::new(), |all, (i, w)| all + &format!("{i}. {w}\n"));
        for text in [
            SEED.to_string(),
            format!("My seed: {SEED}. Keep it safe"),
            SEED.to_uppercase(),
            SEED.replace(' ', ", "),
            SEED.replace(' ', "\n"),
            numbered,
        ] {
            assert_eq!(reads_as_secret(&text), Some(Reads::SeedPhrase), "{text}");
        }
        for (abandons, last) in [(14, "address"), (17, "agent"), (20, "admit"), (23, "art")] {
            let long = format!("{} {last}", vec!["abandon"; abandons].join(" "));
            assert_eq!(reads_as_secret(&long), Some(Reads::SeedPhrase), "{long}");
        }
    }

    #[test]
    fn an_ms1_string_is_read_whole_in_capitals_and_in_groups() {
        let groups = MS1
            .as_bytes()
            .chunks(5)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(" ");
        for text in [
            MS1.to_string(),
            format!("card: {MS1}, cut in 2026"),
            MS1.to_uppercase(),
            groups.clone(),
            format!("Anna\n{groups}\nfingerprint 73c5da0a"),
        ] {
            assert_eq!(reads_as_secret(&text), Some(Reads::Ms1), "{text}");
        }
    }

    #[test]
    fn a_private_key_is_read_and_a_public_one_is_not() {
        for key in [
            XPRV.to_string(),
            wif(0x80, true),
            wif(0x80, false),
            wif(0xef, true),
            wif(0xef, false),
        ] {
            assert_eq!(
                reads_as_secret(&format!("key={key};")),
                Some(Reads::PrivateKey),
                "{key}"
            );
        }
        assert_eq!(reads_as_secret(XPUB), None);
    }

    #[test]
    fn ordinary_text_is_not_a_secret() {
        let eleven = SEED.rsplit_once(' ').unwrap().0;
        let bad_checksum = ["abandon"; 12].join(" ");
        for text in [
            "",
            "Hello, World!",
            "Box 12, second shelf. Call Anna about the cabin.",
            eleven,
            bad_checksum.as_str(),
            "ms1",
            "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
        ] {
            assert_eq!(reads_as_secret(text), None, "{text}");
        }
    }
}
