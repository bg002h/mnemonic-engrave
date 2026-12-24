//! Rows for the text finds of the promise hunt (M3, M4) and of the review of
//! pull request 141.

use std::process::Output;

const MD1: [&str; 3] = [
    "md1pesneqsqyq802gggqpsq95zdx5fvqz4qs54vgsgsf4nc6u4s946ka89vmlgdhsmq",
    "md1pesneqs8pusqatalqfsc7nhxk93d94t27rwdzt8rvqjkkeg9pdvc7zkehdh4cklu",
    "md1pesneqsgq9fat27l2sc9n3pdxa5hc4ggerjvn0dl5ag9ktn2k4g26xfap6qtaefe",
];

fn me(args: &[&str]) -> Output {
    assert_cmd::Command::cargo_bin("me")
        .unwrap()
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `me sysw pack` and `me seal` on a file with this one line; their stderr.
fn pack_and_seal(line: &str) -> [String; 2] {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
    let (input, out) = (path("phrase.txt"), path("out"));
    std::fs::write(&input, format!("{line}\n")).unwrap();
    [
        vec!["sysw", "pack", "--in", &input, "--out", &out],
        vec!["seal", "--seal-secret", "--in", &input, "--out", &out],
    ]
    .map(|args| {
        let run = me(&args);
        let err = text(&run.stderr);
        assert_eq!(run.status.code(), Some(2), "{args:?}\n{err}");
        assert!(
            !std::path::Path::new(&out).exists(),
            "{args:?} wrote a file"
        );
        err
    })
}

/// A seed phrase in another language is refused for that reason, and no word
/// of it is printed.
#[test]
fn hunt_m4_a_phrase_in_another_language_gets_the_true_reason() {
    use bip39::Language as L;
    for (lang, value) in [
        (L::French, "french"),
        (L::Spanish, "spanish"),
        (L::Japanese, "japanese"),
        (L::SimplifiedChinese, "chinese-simplified"),
    ] {
        let phrase = bip39::Mnemonic::from_entropy_in(lang, &[0x7f; 16]).unwrap();
        let phrase = phrase.to_string();
        for err in pack_and_seal(&phrase) {
            for want in [
                format!("a BIP-39 seed phrase in another language ({value})"),
                "reads English phrases only".to_string(),
                "Do not translate the words".to_string(),
                format!("`ms encode --language {value} --in <FILE> --out <NEW FILE>`"),
            ] {
                assert!(err.contains(&want), "no {want:?} in\n{err}");
            }
            for wrong in ["--group-size", "not a BIP-39 mnemonic"] {
                assert!(!err.contains(wrong), "{wrong:?} in\n{err}");
            }
            for word in phrase.split_whitespace() {
                assert!(!err.contains(word), "{word:?} was printed\n{err}");
            }
        }
    }
}

/// An English phrase with a wrong checksum keeps today's reason.
#[test]
fn hunt_m4_a_wrong_english_phrase_keeps_its_reason() {
    for err in pack_and_seal(["abandon"; 12].join(" ").as_str()) {
        assert!(!err.contains("another language"), "{err}");
    }
}

/// `me hash` says whose number it is, and the command it names for a `sysw`
/// payload prints the other one.
#[test]
fn hunt_m3_hash_names_the_payload_it_is_for() {
    let mut args = vec!["hash", "--unsealed"];
    args.extend(MD1);
    let out = me(&args);
    let err = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    for want in [
        "the number the device shows for a `me seal` payload",
        "for a `me sysw pack` payload it shows another number",
        "`me sysw show <FILE>`",
    ] {
        assert!(err.contains(want), "no {want:?} in\n{err}");
    }
    let hash = text(&out.stdout).trim().to_string();
    assert_eq!(hash.len(), 39, "stdout is the number alone: {hash:?}");

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.bin");
    let file = file.to_str().unwrap();
    let mut args = vec!["sysw", "pack", "--no-passphrase", "--out", file];
    args.extend(MD1);
    let out = me(&args);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let show = me(&["sysw", "show", file]);
    let shown = text(&show.stdout) + &text(&show.stderr);
    assert!(shown.contains("digest"), "{shown}");
    assert!(!shown.contains(&hash), "{shown}");

    let help = text(&me(&["hash", "--help"]).stdout);
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        help.contains("It is for a `me seal` payload. For a `me sysw pack` payload"),
        "{help}"
    );
}
