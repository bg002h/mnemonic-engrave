//! Rows for finds M1 and M2 of the promise hunt: `me sysw pack
//! --passphrase-ask`, through a real terminal (`script`, util-linux).
#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Stdio};

use mnemonic_engrave::sysw;

const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
/// 25 BIP-39 words, under the length limit in characters.
const WORDS_25: &str = "add age air all any arm art ask bag bar box boy bus can car cat cry dad \
                        day dog egg end era eye fan";

fn words_24() -> &'static str {
    WORDS_25.rsplit_once(' ').unwrap().0
}

struct Run {
    code: i32,
    /// Everything `me` printed.
    text: String,
    /// The container, if one was written.
    blob: Option<Vec<u8>>,
}

/// Seal one seed, typing `answers`, one line each.
fn ask(answers: &[&str]) -> Run {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("seed.txt"), format!("{SEED}\n")).unwrap();
    let me = assert_cmd::cargo::cargo_bin("me");
    let mut child = Command::new("script")
        .current_dir(dir.path())
        .arg("-qec")
        .arg(format!(
            "'{}' sysw pack --passphrase-ask --in seed.txt --out p.bin",
            me.display()
        ))
        .arg("/dev/null")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`script` (util-linux) is required for the terminal rows");
    let mut typed = answers.join("\n");
    typed.push('\n');
    child
        .stdin
        .take()
        .unwrap()
        .write_all(typed.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    Run {
        code: out.status.code().expect("script was killed"),
        text: String::from_utf8_lossy(&out.stdout).into_owned(),
        blob: std::fs::read(dir.path().join("p.bin")).ok(),
    }
}

/// The library's own bound: the machine has 24 slots.
#[test]
fn hunt_m1_library_takes_24_words_and_refuses_25() {
    let pack = |p: &str| sysw::pack(vec![SEED.into()], Some(p), 100_000);
    assert!(WORDS_25.len() < sysw::wire::PASSPHRASE_MAX);
    assert_eq!(WORDS_25.split(' ').count(), 25);
    assert!(pack(words_24()).is_ok());
    assert_eq!(
        pack(WORDS_25).unwrap_err(),
        sysw::SyswError::PassphraseTooManyWords(25)
    );
}

/// 25 words are refused at the first answer; the second is not asked for.
#[test]
fn hunt_m1_ask_refuses_25_words() {
    let r = ask(&[WORDS_25, WORDS_25]);
    assert_eq!(r.code, 2, "{}", r.text);
    assert!(r.blob.is_none(), "{}", r.text);
    assert!(
        r.text
            .contains("the passphrase has 25 words, and the device takes at most 24"),
        "{}",
        r.text
    );
    assert!(!r.text.contains("passphrase again: "), "{}", r.text);
}

/// The same answer twice seals, and that answer opens it.
#[test]
fn hunt_m2_ask_twice_the_same_seals() {
    let r = ask(&[words_24(), words_24()]);
    assert_eq!(r.code, 0, "{}", r.text);
    let first = r.text.find("passphrase: ").expect("the first prompt");
    let again = r
        .text
        .find("passphrase again: ")
        .expect("the second prompt");
    assert!(first < again, "{}", r.text);
    assert!(
        sysw::open(&r.blob.expect("a container"), Some(words_24())).is_ok(),
        "the typed passphrase does not open the container"
    );
}

/// A slip that is still a list word is caught, and nothing is written.
#[test]
fn hunt_m2_two_different_answers_are_refused() {
    let r = ask(&["cat dog egg eye fan", "cat dog egg eye fat"]);
    assert_eq!(r.code, 2, "{}", r.text);
    assert!(r.blob.is_none(), "{}", r.text);
    assert!(
        r.text.contains("the two passphrases are not the same"),
        "{}",
        r.text
    );
}
