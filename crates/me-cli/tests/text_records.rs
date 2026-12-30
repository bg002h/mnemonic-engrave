//! `me sysw pack` and free text: what the sealing line and the warning say when
//! a text reads as a secret, and that a blank text is refused. The payload of a
//! text that passes does not change.

use assert_cmd::Command;

const SEED: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                    abandon abandon about";
const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
/// BIP-32 test vector 1, chain m.
const XPRV: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi";

fn text(s: &str) -> String {
    let hex: String = s
        .bytes()
        .fold(String::new(), |hex, b| hex + &format!("{b:02x}"));
    format!("text:{hex}")
}

/// Packs `records` from stdin. Gives the exit code, stderr with each run of
/// white space as one space, and whether the file was written.
fn pack(records: &[String], extra: &[&str]) -> (i32, String, bool) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.bin");
    let res = Command::cargo_bin("me")
        .unwrap()
        .args(["sysw", "pack", "--in", "-", "--out", out.to_str().unwrap()])
        .args(extra)
        .write_stdin(records.join("\n"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&res.stderr)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (res.status.code().unwrap(), err, out.exists())
}

const OLD_LINE: &str = "no record in this payload is secret material";
const TEXT_LINE: &str = "NOT SEALED — no record in this payload is of a secret kind, so there is \
                         nothing to encrypt. Free text is never encrypted, whatever it says. The \
                         container is cleartext: anyone holding the file can read it.";

#[test]
fn plain_text_packs_with_a_true_sealing_line_and_no_warning() {
    let (code, err, written) = pack(&[text("Hello, World!")], &[]);
    assert_eq!(code, 0, "{err}");
    assert!(written);
    assert!(err.contains(TEXT_LINE), "{err}");
    assert!(!err.contains(OLD_LINE), "{err}");
    assert!(!err.contains("reads as"), "{err}");
}

#[test]
fn a_text_that_reads_as_a_secret_is_packed_with_a_warning_that_shows_none_of_it() {
    for (secret, name, advice) in [
        (SEED, "a BIP-39 seed phrase", "Give the words by themselves"),
        (MS1, "an ms1 string", "Give the ms1 string by itself"),
        (
            XPRV,
            "a private key",
            "no record that encrypts a private key",
        ),
    ] {
        let (code, err, written) = pack(&[text("shelf 2"), text(&format!("note: {secret}"))], &[]);
        assert_eq!(code, 0, "{err}");
        assert!(written);
        assert!(err.contains(TEXT_LINE), "{err}");
        assert!(
            err.contains(&format!(
                "warning: record 1 (records count from 0) is free text, and it holds what reads as \
                 {name}. Free text is NOT encrypted: anyone who holds the file or the machine can \
                 read it. Do not keep this payload."
            )),
            "{err}"
        );
        assert!(err.contains(advice), "{err}");
        assert!(!err.contains("record 0 (records"), "{err}");
        for word in secret.split_whitespace() {
            assert!(!err.contains(word), "{word}: {err}");
        }
    }
}

/// A sealed payload carries its free text in the clear too.
#[test]
fn the_warning_also_comes_beside_a_sealed_record() {
    for extra in [&["--passphrase-words", "12"][..], &["--no-passphrase"][..]] {
        let (code, err, _) = pack(&[SEED.to_string(), text(SEED)], extra);
        assert_eq!(code, 0, "{err}");
        assert!(
            err.contains("warning: record 1 (records count from 0) is free text"),
            "{err}"
        );
        assert_eq!(
            err.contains("Not sealed: the free text (text:), which is never encrypted."),
            err.contains("sealing: SEALED"),
            "{err}"
        );
    }
}

#[test]
fn a_blank_text_is_refused_and_nothing_is_written() {
    for blank in ["", " ", "\n", " \n \n"] {
        let (code, err, written) = pack(&[text("shelf 2"), text(blank)], &[]);
        assert_eq!(code, 2, "{blank:?}: {err}");
        assert!(!written);
        assert!(
            err.contains(
                "record 1, as given (records count from 0) is a text: record with nothing to \
                 engrave: its text is empty, or only spaces and line breaks. Leave the record out \
                 or give it a text, then re-run."
            ),
            "{err}"
        );
    }
}
