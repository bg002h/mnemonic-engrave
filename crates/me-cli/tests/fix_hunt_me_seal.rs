//! Rows for find F1 of the promise hunt: `me seal` and an incomplete card set
//! in the encrypted section.

use std::process::Output;

/// One md1 card in three strings.
const MD1: [&str; 3] = [
    "md1p33ceqsqyq802gggqpsq95zdx5fvqx4zsqqqqqq99tzyzyzdv7xh9v9l9l6g8we7mqk",
    "md1p33ceqsy94ms7gqw47lsycv0fmntzckj6440phx39n3kqfttv5zskkjr2r6y45lcqax",
    "md1p33ceqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4gm4h5tt04rh7yd",
];
/// One mk1 card in two strings.
const MK1: [&str; 2] = [
    "mk1pptmympqpcqes5vwzw4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3knadnkezxfd4yeqw",
    "mk1pptmymppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg83a0vn07ta736lheuk5380",
];
const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

struct Run {
    out: Output,
    wrote: bool,
}

impl Run {
    fn err(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).into_owned()
    }
}

/// `me seal --seal-secret` on a file with these lines.
fn seal(lines: &[&str]) -> Run {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("cards.txt");
    let uf2 = dir.path().join("p.uf2");
    std::fs::write(&input, lines.join("\n") + "\n").unwrap();
    let out = assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(["seal", "--seal-secret", "--iterations", "100000", "--in"])
        .arg(&input)
        .arg("--out")
        .arg(&uf2)
        .output()
        .unwrap();
    Run {
        out,
        wrote: uf2.exists(),
    }
}

fn whole() -> Vec<&'static str> {
    let mut v = vec![SEED];
    v.extend(MK1);
    v.extend(MD1);
    v
}

/// Refused before a passphrase is shown, with nothing written.
fn assert_refused(r: &Run, wants: &[&str]) {
    let err = r.err();
    assert_eq!(r.out.status.code(), Some(2), "{err}");
    assert!(!r.wrote, "a refusal wrote the UF2\n{err}");
    assert!(!err.contains("passphrase"), "{err}");
    for want in wants {
        assert!(err.contains(want), "no {want:?} in\n{err}");
    }
}

/// The control: the whole set seals.
#[test]
fn hunt_f1_whole_set_seals() {
    let r = seal(&whole());
    assert_eq!(r.out.status.code(), Some(0), "{}", r.err());
    assert!(r.wrote);
    assert!(r.err().contains("passphrase — write this down"));
}

/// Each card string left out in turn: refused, and the string is named.
#[test]
fn hunt_f1_each_missing_string_is_refused_and_named() {
    let whole = whole();
    for (drop, want) in [
        (
            1,
            "the mk1 card at record 1 has 1 of its 2 strings: string 1 is missing",
        ),
        (
            2,
            "the mk1 card at record 1 has 1 of its 2 strings: string 2 is missing",
        ),
        (
            3,
            "the md1 card at record 3 has 2 of its 3 strings: string 1 is missing",
        ),
        (
            4,
            "the md1 card at record 3 has 2 of its 3 strings: string 2 is missing",
        ),
        (
            5,
            "the md1 card at record 3 has 2 of its 3 strings: string 3 is missing",
        ),
    ] {
        let mut lines = whole.clone();
        lines.remove(drop);
        let r = seal(&lines);
        assert_refused(&r, &[want, "Nothing was sealed."]);
    }
}

/// Every incomplete card is named, and every missing string of it.
#[test]
fn hunt_f1_all_incomplete_cards_are_named() {
    let r = seal(&[MD1[1], MK1[1]]);
    assert_refused(
        &r,
        &[
            "the md1 card at record 0 has 1 of its 3 strings: strings 1, 3 are missing",
            "the mk1 card at record 1 has 1 of its 2 strings: string 1 is missing",
        ],
    );
}

/// A repeated string does not stand in for a missing one.
#[test]
fn hunt_f1_a_repeated_string_does_not_hide_a_missing_one() {
    let r = seal(&[MD1[0], MD1[1], MD1[1]]);
    assert_refused(
        &r,
        &["the md1 card at record 0 has 2 of its 3 strings: string 3 is missing"],
    );
}

/// A string that does not read keeps its own refusal: it is not "missing".
#[test]
fn hunt_f1_a_damaged_string_is_not_called_missing() {
    let bad = MD1[2].replacen("fat", "fas", 1);
    let r = seal(&[MD1[0], MD1[1], &bad]);
    assert_refused(
        &r,
        &["record 2 (records count from 0) in the encrypted section"],
    );
    assert!(!r.err().contains("missing"), "{}", r.err());
}

/// The library's v2 writer refuses the same card and writes the whole one.
/// (A payload with titles holds ms1 records only, so no card sits in one.)
#[test]
fn hunt_f1_seal_v2_refuses_a_card_that_lacks_a_string() {
    use mnemonic_engrave::seal::{seal_v2, Payload, SealError};
    let write = |secret: Vec<String>| {
        let public = vec![];
        seal_v2(Payload { public, secret }, None, SEED, 0, 100_000)
    };
    let mut records: Vec<String> = whole().iter().map(|s| s.to_string()).collect();
    write(records.clone()).unwrap();
    records.remove(4);
    match write(records) {
        Err(SealError::SecretCards(faults)) => {
            assert_eq!(faults.len(), 1, "{faults:?}");
            assert!(faults[0].contains("string 2 is missing"), "{faults:?}");
        }
        other => panic!("not refused as an incomplete card: {other:?}"),
    }
}
