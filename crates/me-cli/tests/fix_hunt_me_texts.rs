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
